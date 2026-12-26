use std::sync::Arc;
use std::time::Duration;

use tokio::sync::watch;
use tokio::time::Instant;

use super::close_session::close_session;
use super::constants::{CLOSE_QUESTION_PROMPT, SAVE_PROMPT, STEP_SILENCE_LIMIT};
use super::read_step_answer::read_step_answer;
use super::step_ending::StepEnding;
use super::step_host::StepHost;
use super::step_order::StepOrder;
use super::step_run::StepRun;
use crate::claude::backup_model::BackupModel;
use crate::claude::claude_error::ClaudeError;
use crate::claude::claude_starter::ClaudeStarter;
use crate::claude::messages::claude_message::ClaudeMessage;
use crate::claude::messages::content_block::ContentBlock;
use crate::claude::session_connection::SessionConnection;
use crate::claude::user_message::user_message;
use crate::events::office_event::OfficeEvent;
use crate::events::office_event_bus::OfficeEventBus;
use crate::events::work_finished_status::WorkFinishedStatus;
use crate::floor_plan::floor_plan_service::FloorPlanService;
use crate::session::running_sessions::RunningSessions;
use crate::work::text::shorten::shorten;
use crate::work::usage::usage_watch_service::UsageWatchService;

const SUMMARY_LENGTH: usize = 300;

/// Runs a step's session from its prompt to its answer, and ends it when the office says so, whether
/// the agent listens or not. What the agent does is drawn at its desk.
#[derive(Debug)]
pub struct StepDriverService {
    pub claude: ClaudeStarter,
    pub running: RunningSessions,
    pub usage: Arc<UsageWatchService>,
    pub floor_plan: Arc<FloorPlanService>,
    pub events: Arc<OfficeEventBus>,
    pub save_grace: Duration,
}

impl StepDriverService {
    pub async fn run(
        &self,
        run: StepRun,
        orders: watch::Receiver<StepOrder>,
        on_session_id: impl FnMut(&str) + Send,
    ) -> StepEnding {
        let seating = self.floor_plan.seat(&run.actor_id);
        if seating.arrived {
            self.events.publish(OfficeEvent::OccupantArrived {
                occupant: seating.occupant,
            });
        }
        self.events.publish(OfficeEvent::WorkStarted {
            actor_id: run.actor_id.clone(),
            task_id: run.work_id.clone(),
            assignment: run.assignment.clone(),
        });
        let (actor_id, work_id) = (run.actor_id.clone(), run.work_id.clone());
        let ending = self.converse(run, orders, on_session_id).await;
        let (status, summary) = match &ending {
            StepEnding::Finished(report) => (
                WorkFinishedStatus::Completed,
                report["summary"].as_str().unwrap_or("Done.").to_owned(),
            ),
            StepEnding::Saved(_) => (WorkFinishedStatus::Stopped, "Saved, to go on later.".to_owned()),
            StepEnding::Waiting(_) => (WorkFinishedStatus::Stopped, "Waits for an answer.".to_owned()),
            StepEnding::LimitReached => (WorkFinishedStatus::Stopped, "The plan's limit is reached.".to_owned()),
            StepEnding::Failed(reason) | StepEnding::Unavailable(reason) => {
                (WorkFinishedStatus::Failed, reason.clone())
            }
        };
        self.events.publish(OfficeEvent::WorkFinished {
            actor_id,
            task_id: work_id,
            status,
            summary: shorten(&summary, SUMMARY_LENGTH),
            usage: None,
            session_id: None,
        });

        ending
    }

    async fn converse(
        &self,
        run: StepRun,
        mut orders: watch::Receiver<StepOrder>,
        mut on_session_id: impl FnMut(&str) + Send,
    ) -> StepEnding {
        if *orders.borrow() != StepOrder::GoOn {
            return StepEnding::Saved(None);
        }
        let mut backup_model = BackupModel::new(run.options.backup_model.clone());
        let host = run.host.clone();
        let mut connection = match self.claude.start(run.options, run.host).await {
            Ok(connection) => connection,
            Err(error) => return StepEnding::Unavailable(error.to_string()),
        };
        self.running.note(&connection.session);
        if let Err(error) = connection.session.send_prompt(user_message(&run.prompt, &[])) {
            close_session(connection).await;

            return StepEnding::Failed(error.to_string());
        }
        let ending = self
            .follow(
                &mut connection,
                &host,
                &run.actor_id,
                &mut orders,
                &mut backup_model,
                &mut on_session_id,
            )
            .await
            .unwrap_or_else(|error| StepEnding::Failed(error.to_string()));
        close_session(connection).await;

        ending
    }

    async fn follow(
        &self,
        connection: &mut SessionConnection,
        host: &StepHost,
        actor_id: &str,
        orders: &mut watch::Receiver<StepOrder>,
        backup_model: &mut BackupModel,
        on_session_id: &mut (impl FnMut(&str) + Send),
    ) -> Result<StepEnding, ClaudeError> {
        let mut last_heard = Instant::now();
        let mut stops_at: Option<Instant> = None;
        let mut trouble: Option<String> = None;
        let mut was_reminded = false;
        loop {
            let received = tokio::select! {
                received = connection.messages.recv() => received,
                Ok(()) = orders.changed() => {
                    match *orders.borrow_and_update() {
                        StepOrder::GoOn => {}
                        StepOrder::Cancel => return Ok(StepEnding::Saved(None)),
                        StepOrder::Save => {
                            stops_at.get_or_insert(Instant::now() + self.save_grace);
                            connection.session.send_prompt(user_message(SAVE_PROMPT, &[]))?;
                        }
                    }
                    continue;
                }
                () = sleep_until(stops_at), if stops_at.is_some() => return Ok(StepEnding::Saved(None)),
                () = tokio::time::sleep_until(last_heard + STEP_SILENCE_LIMIT) => {
                    return Ok(StepEnding::Failed("the agent went silent".to_owned()));
                }
            };
            last_heard = Instant::now();
            let received = received.ok_or(ClaudeError::Closed)??;
            if let Some(session_id) = &received.session_id {
                on_session_id(session_id);
            }
            let is_limited = backup_model.takes(&received.message);
            match &received.message {
                ClaudeMessage::RateLimitEvent(event) => {
                    self.usage.note_event(&event.rate_limit_info);
                    if event.is_using_overage() && !backup_model.switch(connection.session.as_ref()).await? {
                        self.usage.note_limit_hit();
                        return Ok(StepEnding::LimitReached);
                    }
                }
                ClaudeMessage::Assistant(assistant) if assistant.parent_tool_use_id.is_none() => {
                    if assistant.is_rate_limited() && !is_limited {
                        self.usage.note_limit_hit();
                        return Ok(StepEnding::LimitReached);
                    }
                    trouble.clone_from(&assistant.error);
                    self.draw_tools(actor_id, &assistant.message.content);
                }
                ClaudeMessage::Result(_) if is_limited => {
                    backup_model.take_over(connection.session.as_ref()).await?;
                }
                ClaudeMessage::Result(result) => {
                    let ending = read_step_answer(result, trouble.take(), stops_at.is_some());
                    if matches!(ending, Some(StepEnding::Finished(_)))
                        && stops_at.is_none()
                        && !was_reminded
                        && host.has_open_question()
                    {
                        was_reminded = true;
                        connection
                            .session
                            .send_prompt(user_message(CLOSE_QUESTION_PROMPT, &[]))?;
                        continue;
                    }
                    if let Some(ending) = ending {
                        return Ok(ending);
                    }
                }
                _ => {}
            }
        }
    }

    fn draw_tools(&self, actor_id: &str, content: &[ContentBlock]) {
        for block in content {
            if let ContentBlock::ToolUse { name } = block {
                self.events.publish(OfficeEvent::WorkTool {
                    actor_id: actor_id.to_owned(),
                    tool: name.clone(),
                });
            }
        }
    }
}

async fn sleep_until(moment: Option<Instant>) {
    match moment {
        Some(moment) => tokio::time::sleep_until(moment).await,
        None => std::future::pending().await,
    }
}

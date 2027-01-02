use std::sync::Arc;
use std::time::Duration;

use tokio::sync::watch;
use tokio::time::Instant;

use super::close_session::close_session;
use super::constants::{CLOSE_QUESTION_PROMPT, SAVE_PROMPT, STEP_SILENCE_LIMIT};
use super::draw_work_started::draw_work_started;
use super::note_app_use::note_app_use;
use super::read_step_answer::read_step_answer;
use super::step_desk::StepDesk;
use super::step_ending::StepEnding;
use super::step_host::StepHost;
use super::step_order::StepOrder;
use super::step_progress::StepProgress;
use super::step_result::StepResult;
use super::step_run::StepRun;
use super::summarize_report::summarize_report;
use crate::claude::backup_model::BackupModel;
use crate::claude::claude_error::ClaudeError;
use crate::claude::claude_starter::ClaudeStarter;
use crate::claude::messages::claude_message::ClaudeMessage;
use crate::claude::messages::content_block::ContentBlock;
use crate::claude::session_connection::SessionConnection;
use crate::claude::user_message::user_message;
use crate::events::office_event::OfficeEvent;
use crate::events::office_event_bus::OfficeEventBus;
use crate::events::tool_call::describe_tool_call::describe_tool_call;
use crate::events::work_finished_status::WorkFinishedStatus;
use crate::floor_plan::floor_plan_service::FloorPlanService;
use crate::session::running_sessions::RunningSessions;
use crate::work::tasks::step_note::StepNote;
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
    /// How long a run may be before it hands over to the next one.
    pub run_length: Duration,
}

impl StepDriverService {
    pub async fn run(
        &self,
        run: StepRun,
        orders: watch::Receiver<StepOrder>,
        mut on_session_id: impl FnMut(&str) + Send,
    ) -> StepResult {
        draw_work_started(
            &self.events,
            &self.floor_plan,
            &run.actor_id,
            &run.work_id,
            &run.assignment,
        );
        let host = run.host.clone();
        let (actor_id, work_id) = (run.actor_id.clone(), run.work_id.clone());
        let (mut has_begun, mut cost_usd) = (false, 0.0);
        let (mut ending, note) = self
            .converse(run, orders, |progress| match progress {
                StepProgress::Session(session_id) => {
                    has_begun = true;
                    on_session_id(session_id);
                }
                StepProgress::Cost(so_far) => cost_usd = so_far,
            })
            .await;
        if let StepEnding::Finished(report) = &mut ending {
            note_app_use(report, &host);
        }
        let (status, summary) = match &ending {
            StepEnding::Finished(report) => (WorkFinishedStatus::Completed, summarize_report(report)),
            StepEnding::Saved | StepEnding::TimeUp => {
                (WorkFinishedStatus::Stopped, "Saved, to go on later.".to_owned())
            }
            StepEnding::Waiting => (WorkFinishedStatus::Stopped, "Waits for an answer.".to_owned()),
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

        StepResult {
            ending,
            note,
            has_begun,
            cost_usd,
        }
    }

    async fn converse(
        &self,
        run: StepRun,
        mut orders: watch::Receiver<StepOrder>,
        mut on_progress: impl FnMut(StepProgress<'_>) + Send,
    ) -> (StepEnding, Option<StepNote>) {
        if *orders.borrow() != StepOrder::GoOn {
            return (StepEnding::Saved, None);
        }
        let mut backup_model = BackupModel::new(run.options.backup_model.clone());
        let host = run.host.clone();
        let desk = StepDesk {
            actor_id: run.actor_id.clone(),
            root: run.options.cwd.clone(),
        };
        let mut connection = match self.claude.start(run.options, run.host).await {
            Ok(connection) => connection,
            Err(error) => return (StepEnding::Unavailable(error.to_string()), None),
        };
        self.running.note(&connection.session);
        if let Err(error) = connection.session.send_prompt(user_message(&run.prompt, &[])) {
            close_session(connection).await;

            return (StepEnding::Failed(error.to_string()), None);
        }
        let ending = self
            .follow(
                &mut connection,
                &host,
                &desk,
                &mut orders,
                &mut backup_model,
                &mut on_progress,
            )
            .await
            .unwrap_or_else(|error| (StepEnding::Failed(error.to_string()), None));
        close_session(connection).await;

        ending
    }

    async fn follow(
        &self,
        connection: &mut SessionConnection,
        host: &StepHost,
        desk: &StepDesk,
        orders: &mut watch::Receiver<StepOrder>,
        backup_model: &mut BackupModel,
        on_progress: &mut (impl FnMut(StepProgress<'_>) + Send),
    ) -> Result<(StepEnding, Option<StepNote>), ClaudeError> {
        let mut last_heard = Instant::now();
        let mut stops_at: Option<Instant> = None;
        let mut trouble: Option<String> = None;
        let mut was_reminded = false;
        let time_up = last_heard + self.run_length;
        let mut is_time_up = false;
        let saved = |is_time_up| {
            if is_time_up {
                StepEnding::TimeUp
            } else {
                StepEnding::Saved
            }
        };
        loop {
            let received = tokio::select! {
                received = connection.messages.recv() => received,
                Ok(()) = orders.changed() => {
                    match *orders.borrow_and_update() {
                        StepOrder::GoOn => {}
                        StepOrder::Cancel => return Ok((StepEnding::Saved, None)),
                        StepOrder::Save => {
                            is_time_up = false;
                            if stops_at.is_none() {
                                stops_at = Some(Instant::now() + self.save_grace);
                                connection.session.send_prompt(user_message(SAVE_PROMPT, &[]))?;
                            }
                        }
                    }
                    continue;
                }
                () = sleep_until(stops_at), if stops_at.is_some() => return Ok((saved(is_time_up), None)),
                () = tokio::time::sleep_until(time_up), if stops_at.is_none() => {
                    is_time_up = true;
                    stops_at = Some(Instant::now() + self.save_grace);
                    connection.session.send_prompt(user_message(SAVE_PROMPT, &[]))?;
                    continue;
                }
                () = tokio::time::sleep_until(last_heard + STEP_SILENCE_LIMIT) => {
                    return Ok((StepEnding::Failed("the agent went silent".to_owned()), None));
                }
            };
            last_heard = Instant::now();
            let received = received.ok_or(ClaudeError::Closed)??;
            if let Some(session_id) = &received.session_id {
                on_progress(StepProgress::Session(session_id));
            }
            if let ClaudeMessage::Result(result) = &received.message {
                on_progress(StepProgress::Cost(result.total_cost_usd));
            }
            let is_limited = backup_model.takes(&received.message);
            match &received.message {
                ClaudeMessage::RateLimitEvent(event) => {
                    self.usage.note_event(&event.rate_limit_info);
                    if event.is_using_overage() && !backup_model.switch(connection.session.as_ref()).await? {
                        self.usage.note_limit_hit();
                        return Ok((StepEnding::LimitReached, None));
                    }
                }
                ClaudeMessage::Assistant(assistant) if assistant.parent_tool_use_id.is_none() => {
                    if assistant.is_rate_limited() && !is_limited {
                        self.usage.note_limit_hit();
                        return Ok((StepEnding::LimitReached, None));
                    }
                    trouble.clone_from(&assistant.error);
                    if let Some(model) = assistant.model() {
                        self.events.work().note_model(&desk.actor_id, model);
                    }
                    self.draw_tools(desk, &assistant.message.content);
                }
                ClaudeMessage::Result(_) if is_limited => {
                    backup_model.take_over(connection.session.as_ref()).await?;
                }
                ClaudeMessage::Result(result) => {
                    let ending = read_step_answer(result, trouble.take(), stops_at.is_some());
                    if matches!(ending, Some((StepEnding::Finished(_), _)))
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
                    match ending {
                        Some((StepEnding::Saved, note)) => return Ok((saved(is_time_up), note)),
                        Some(ending) => return Ok(ending),
                        None => {}
                    }
                }
                _ => {}
            }
        }
    }

    fn draw_tools(&self, desk: &StepDesk, content: &[ContentBlock]) {
        for block in content {
            if let ContentBlock::ToolUse { name, input } = block {
                self.events.publish(OfficeEvent::WorkTool {
                    actor_id: desk.actor_id.clone(),
                    tool: name.clone(),
                    detail: describe_tool_call(input, Some(&desk.root)),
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

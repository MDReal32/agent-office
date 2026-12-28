use std::sync::Arc;

use futures_util::FutureExt;
use futures_util::future::BoxFuture;
use indexmap::IndexMap;
use serde_json::Value;

use super::answer_input::AnswerInput;
use super::change_input::ChangeInput;
use super::constants::{
    ADD_TASK, ASK_COORDINATOR, CHANGE_WORK, DECIDE_IDEA, GET_STATUS, LIST_IDEAS, ONLY_THE_OWNER, PROPOSE_IDEA,
    REMEMBER_RULE, SETTLE_QUESTION, WORK_SERVER,
};
use super::idea_verdict::IdeaVerdict;
use super::list_work_tools::list_work_tools;
use super::question_input::QuestionInput;
use super::task_input::TaskInput;
use super::verdict_input::VerdictInput;
use super::work_change::WorkChange;
use crate::mcp::mcp_server::McpServer;
use crate::mcp::mcp_tool::McpTool;
use crate::mcp::mcp_tool_result::McpToolResult;
use crate::session::coordinator_turns::CoordinatorTurns;
use crate::session::office_session_service::OfficeSessionService;
use crate::validation::read_checked::read_checked;
use crate::work::ideas::describe_ideas::describe_ideas;
use crate::work::ideas::idea_input::IdeaInput;
use crate::work::ideas::idea_state::IdeaState;
use crate::work::ideas::propose_idea::propose_idea;
use crate::work::messages::cancel_feature::cancel_feature;
use crate::work::messages::choose_project::choose_project;
use crate::work::messages::describe_questions::describe_questions;
use crate::work::messages::keep_rule::keep_rule;
use crate::work::messages::pause_work::pause_work;
use crate::work::messages::place_work::place_work;
use crate::work::messages::queue_feature::queue_feature;
use crate::work::messages::queue_place::QueuePlace;
use crate::work::messages::read_status::read_status;
use crate::work::messages::resume_work::resume_work;
use crate::work::messages::work_target::WorkTarget;
use crate::work::service::work_service::WorkService;
use crate::work::talk::list_open_questions::list_open_questions;
use crate::work::talk::settle_question::settle_question;
use crate::work::talk::speaker::Speaker;
use crate::work::talk::talk_message::TalkMessage;

/// Lets the coordinator run the office's own work. Everybody may hear how it goes, and only the
/// owner's words change it.
#[derive(Debug)]
pub struct WorkServer {
    pub work: Arc<WorkService>,
    pub turns: Arc<CoordinatorTurns>,
    /// The coordinators of a home's repositories, by the repository's name.
    pub coordinators: IndexMap<String, Arc<OfficeSessionService>>,
}

impl WorkServer {
    async fn answer(&self, name: &str, arguments: Value) -> Result<String, String> {
        if name == GET_STATUS {
            return self.describe_work().await.map_err(|error| error.to_string());
        }
        if name == LIST_IDEAS {
            let ideas = self.work.tools.ideas.store.ideas();
            return ideas
                .map(|ideas| describe_ideas(&ideas))
                .map_err(|error| error.to_string());
        }
        if name == ASK_COORDINATOR {
            return self.ask_coordinator(read_checked(arguments)?).await;
        }
        if !self.turns.is_with_owner() {
            return Err(ONLY_THE_OWNER.to_owned());
        }

        match name {
            ADD_TASK => self.add_task(&read_checked(arguments)?),
            CHANGE_WORK => self.change(read_checked(arguments)?),
            REMEMBER_RULE => {
                let rule: TaskInput = read_checked(arguments)?;
                self.check_project(rule.project.as_deref())?;

                let place = self.work.tools.chat.place();
                let named = rule.project.as_deref().or(place.project());

                keep_rule(&self.work.tools, named, &rule.text)
                    .await
                    .map_err(|error| error.to_string())
            }
            SETTLE_QUESTION => self.settle(read_checked(arguments)?).await,
            PROPOSE_IDEA => self.propose(&read_checked(arguments)?),
            DECIDE_IDEA => self.decide(read_checked(arguments)?),
            _ => Err(format!("The office has no tool called {name}.")),
        }
    }

    async fn ask_coordinator(&self, question: QuestionInput) -> Result<String, String> {
        let Some(coordinator) = self.coordinators.get(&question.repository) else {
            let known: Vec<&str> = self.coordinators.keys().map(String::as_str).collect();
            return Err(format!(
                "There is no coordinator for {}. There are ones for: {}.",
                question.repository,
                known.join(", ")
            ));
        };
        coordinator.start();

        coordinator
            .ask(&question.text, &[])
            .await
            .map_err(|problem| format!("The coordinator of {} couldn't answer: {problem}.", question.repository))
    }

    async fn describe_work(&self) -> rusqlite::Result<String> {
        let status = read_status(&self.work, None).await?;

        Ok(format!("{status}{}", describe_questions(&self.work.tools)?))
    }

    async fn settle(&self, answer: AnswerInput) -> Result<String, String> {
        let tools = &self.work.tools;
        let questions = list_open_questions(tools).map_err(|error| error.to_string())?;
        let Some(question) = questions.iter().find(|question| question.id == answer.id) else {
            return Err(format!(
                "Question {} isn't open. get_status lists those that are.",
                answer.id
            ));
        };
        let word = TalkMessage::new(question.feature_id, Speaker::Owner, answer.text);
        settle_question(tools, question, word)
            .await
            .map_err(|error| error.to_string())?;

        Ok("Passed on. They go on with it, and it's in the project brain.".to_owned())
    }

    /// Queues a task, unless the same one is under way already: a turn that broke off is asked again.
    fn add_task(&self, task: &TaskInput) -> Result<String, String> {
        self.check_project(task.project.as_deref())?;
        let tools = &self.work.tools;
        let place = tools.chat.place();
        let named = task.project.as_deref().or(place.project());
        let chosen = choose_project(tools, named, &task.text).map_err(|error| error.to_string())?;
        let Some((project, is_guess)) = chosen else {
            return Err("The office works on no project.".to_owned());
        };
        let features = tools.store.features().map_err(|error| error.to_string())?;
        let same = features.iter().find(|feature| {
            feature.project == project && feature.request == task.text.trim() && feature.state.is_unfinished()
        });
        if let Some(same) = same {
            tools.chat.note_feature(same.id);
            return Ok(format!("“{}” is under way already, as #{}.", same.title, same.id));
        }
        let feature =
            queue_feature(&self.work, None, (&project, is_guess), &task.text).map_err(|error| error.to_string())?;
        tools.chat.note_feature(feature.id);

        Ok(feature.facts)
    }

    fn propose(&self, input: &IdeaInput) -> Result<String, String> {
        self.check_project(input.project.as_deref())?;
        let tools = &self.work.tools;
        let text = format!("{} {}", input.title, input.text);
        let place = tools.chat.place();
        let named = input.project.as_deref().or(place.project());
        let chosen = choose_project(tools, named, &text).map_err(|error| error.to_string())?;
        let Some((project, _)) = chosen else {
            return Err("The office works on no project.".to_owned());
        };

        propose_idea(tools, &project, Speaker::Coordinator, input)
    }

    fn decide(&self, input: VerdictInput) -> Result<String, String> {
        let ideas = &self.work.tools.ideas;
        let (verdict, done) = match input.verdict {
            IdeaVerdict::Approve => (
                IdeaState::Approved,
                "Approved. The office queues it and says so in its post.",
            ),
            IdeaVerdict::Reject => (IdeaState::Rejected, "Turned down, and the reason is remembered."),
        };
        let was_open = ideas
            .decide(input.id, verdict, None, input.reason)
            .map_err(|error| error.to_string())?;
        if !was_open {
            return Err(format!(
                "Idea {} isn't open. list_ideas tells what became of it.",
                input.id
            ));
        }

        Ok(done.to_owned())
    }

    fn change(&self, input: ChangeInput) -> Result<String, String> {
        self.check_project(input.project.as_deref())?;
        let work = &self.work;
        let target = WorkTarget::of(input.project, input.id);
        let changed = match input.change {
            WorkChange::Pause => pause_work(work, target),
            WorkChange::Resume => resume_work(work, target),
            WorkChange::Cancel => cancel_feature(work, input.id),
            WorkChange::First => place_work(work, target, QueuePlace::First),
            WorkChange::Usual => place_work(work, target, QueuePlace::Usual),
            WorkChange::Last => place_work(work, target, QueuePlace::Last),
        };

        changed.map_err(|error| error.to_string())
    }

    fn check_project(&self, named: Option<&str>) -> Result<(), String> {
        let projects = &self.work.tools.config.projects;
        let Some(named) = named.filter(|named| !projects.contains_key(*named)) else {
            return Ok(());
        };
        let known: Vec<&str> = projects.keys().map(String::as_str).collect();

        Err(format!(
            "There is no project called {named}. There are: {}.",
            known.join(", ")
        ))
    }
}

impl McpServer for WorkServer {
    fn name(&self) -> &str {
        WORK_SERVER
    }

    fn tools(&self) -> Vec<McpTool> {
        list_work_tools(
            &self.work.tools.config.projects.keys().collect::<Vec<_>>(),
            &self.coordinators.keys().collect::<Vec<_>>(),
        )
    }

    fn call_tool<'a>(&'a self, name: &'a str, arguments: Value) -> BoxFuture<'a, McpToolResult> {
        async move {
            match self.answer(name, arguments).await {
                Ok(text) => McpToolResult::done(text),
                Err(problem) => McpToolResult::failed(problem),
            }
        }
        .boxed()
    }
}

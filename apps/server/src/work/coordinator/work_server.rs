use std::sync::Arc;

use futures_util::FutureExt;
use futures_util::future::BoxFuture;
use serde_json::Value;

use super::answer_input::AnswerInput;
use super::change_input::ChangeInput;
use super::constants::{
    ADD_TASK, CHANGE_WORK, GET_STATUS, ONLY_THE_OWNER, REMEMBER_RULE, SETTLE_QUESTION, WORK_SERVER,
};
use super::list_work_tools::list_work_tools;
use super::task_input::TaskInput;
use super::work_change::WorkChange;
use crate::mcp::mcp_server::McpServer;
use crate::mcp::mcp_tool::McpTool;
use crate::mcp::mcp_tool_result::McpToolResult;
use crate::session::coordinator_turns::CoordinatorTurns;
use crate::validation::read_checked::read_checked;
use crate::work::messages::cancel_feature::cancel_feature;
use crate::work::messages::choose_project::choose_project;
use crate::work::messages::describe_questions::describe_questions;
use crate::work::messages::keep_rule::keep_rule;
use crate::work::messages::pause_work::pause_work;
use crate::work::messages::place_feature::place_feature;
use crate::work::messages::queue_feature::queue_feature;
use crate::work::messages::queue_place::QueuePlace;
use crate::work::messages::read_status::read_status;
use crate::work::messages::resume_work::resume_work;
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
}

impl WorkServer {
    async fn answer(&self, name: &str, arguments: Value) -> Result<String, String> {
        if name == GET_STATUS {
            return self.describe_work().await.map_err(|error| error.to_string());
        }
        if !self.turns.is_with_owner() {
            return Err(ONLY_THE_OWNER.to_owned());
        }

        match name {
            ADD_TASK => self.add_task(&read_checked(arguments)?),
            CHANGE_WORK => self.change(read_checked(arguments)?).map_err(|error| error.to_string()),
            REMEMBER_RULE => {
                let rule: TaskInput = read_checked(arguments)?;
                self.check_project(rule.project.as_deref())?;

                keep_rule(&self.work.tools, rule.project.as_deref(), &rule.text)
                    .await
                    .map_err(|error| error.to_string())
            }
            SETTLE_QUESTION => self.settle(read_checked(arguments)?).await,
            _ => Err(format!("The office has no tool called {name}.")),
        }
    }

    async fn describe_work(&self) -> rusqlite::Result<String> {
        let status = read_status(&self.work).await?;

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
        let chosen = choose_project(tools, task.project.as_deref(), &task.text).map_err(|error| error.to_string())?;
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

    fn change(&self, input: ChangeInput) -> rusqlite::Result<String> {
        let (work, id) = (&self.work, input.id);

        match input.change {
            WorkChange::Pause => pause_work(work, id),
            WorkChange::Resume => resume_work(work, id),
            WorkChange::Cancel => cancel_feature(work, id),
            WorkChange::First => place_feature(work, id, QueuePlace::First),
            WorkChange::Usual => place_feature(work, id, QueuePlace::Usual),
            WorkChange::Last => place_feature(work, id, QueuePlace::Last),
        }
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
        list_work_tools(&self.work.tools.config.projects.keys().collect::<Vec<_>>())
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

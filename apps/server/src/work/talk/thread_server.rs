use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};

use futures_util::FutureExt;
use futures_util::future::BoxFuture;
use serde_json::Value;

use super::constants::{
    ASK, DECIDE, NO_OPEN_QUESTION, READ_BRIEF, READ_HANDOFFS, READ_THREAD, SAY, SHARE_IDEA, THREAD_SERVER,
};
use super::decision_input::DecisionInput;
use super::describe_talk::describe_talk;
use super::keep_decision::keep_decision;
use super::list_thread_tools::list_thread_tools;
use super::question::Question;
use super::speaker::Speaker;
use super::talk_message::TalkMessage;
use super::thread_part::ThreadPart;
use super::thread_reading::ThreadReading;
use super::word_input::WordInput;
use crate::mcp::mcp_server::McpServer;
use crate::mcp::mcp_tool::McpTool;
use crate::mcp::mcp_tool_result::McpToolResult;
use crate::validation::read_checked::read_checked;
use crate::work::flow::work_tools::WorkTools;
use crate::work::handoffs::describe_handoff::describe_handoff;
use crate::work::handoffs::handoff_writer::HandoffWriter;
use crate::work::ideas::propose_idea::propose_idea;
use crate::work::office_log::constants::READ_LOG;
use crate::work::office_log::log_scope::LogScope;
use crate::work::office_log::read_office_log::read_office_log;
use crate::work::tasks::decision::Decision;

/// Lets the agent of a step talk with its colleagues in the feature's thread.
#[derive(Debug)]
pub struct ThreadServer {
    pub tools: Arc<WorkTools>,
    pub project: String,
    pub feature_id: i64,
    pub task_id: i64,
    pub speaker: Speaker,
    /// What its agent was told to begin with.
    pub brief: String,
    /// The last message its agent has seen.
    pub last_seen: AtomicI64,
}

impl ThreadServer {
    pub fn has_open_question(&self) -> bool {
        self.open_question().is_ok_and(|question| question.is_some())
    }

    fn open_question(&self) -> Result<Option<Question>, String> {
        self.tools
            .talk
            .open_question(self.task_id)
            .map_err(|error| error.to_string())
    }

    async fn answer(&self, name: &str, arguments: Value) -> Result<String, String> {
        match name {
            READ_BRIEF => Ok(self.brief.clone()),
            READ_LOG => read_office_log(
                &self.tools,
                &LogScope::Only(self.project.clone()),
                &read_checked(arguments)?,
            ),
            READ_THREAD => self.read(&read_checked(arguments)?).map_err(|error| error.to_string()),
            READ_HANDOFFS => self.read_handoffs().map_err(|error| error.to_string()),
            SAY => self.say(read_checked(arguments)?),
            ASK => self.ask(read_checked(arguments)?),
            DECIDE => self.decide(read_checked(arguments)?).await,
            SHARE_IDEA => propose_idea(&self.tools, &self.project, self.speaker, &read_checked(arguments)?),
            _ => Err(format!("The thread has no tool called {name}.")),
        }
    }

    fn read(&self, reading: &ThreadReading) -> rusqlite::Result<String> {
        let talk = &self.tools.talk;
        let question = talk.open_question(self.task_id)?;
        let part = if reading.older {
            ThreadPart::Older
        } else {
            ThreadPart::After(self.last_seen.load(Ordering::Relaxed))
        };
        let thread = describe_talk(talk, self.feature_id, self.speaker, part)?;
        if let Some(question) = question {
            talk.note_seen(&question)?;
        }

        let Some(thread) = thread else {
            return Ok("Nobody has said anything new.".to_owned());
        };
        self.last_seen.store(thread.last_id, Ordering::Relaxed);

        Ok(thread.text)
    }

    fn read_handoffs(&self) -> rusqlite::Result<String> {
        let writer = HandoffWriter {
            task_id: self.task_id,
            role: self.speaker,
        };
        let handoffs: Vec<String> = self
            .tools
            .handoffs
            .handoffs_after(writer, 0)?
            .iter()
            .enumerate()
            .map(|(index, handoff)| describe_handoff(index + 1, handoff))
            .collect();
        if handoffs.is_empty() {
            return Ok("You are the first on this task.".to_owned());
        }

        Ok(handoffs.join("\n\n"))
    }

    fn say(&self, word: WordInput) -> Result<String, String> {
        let message = TalkMessage {
            question_id: self.open_question()?.map(|question| question.id),
            to: word.to,
            ..TalkMessage::new(self.feature_id, self.speaker, word.text)
        };
        self.tools.talk.say(message, false).map_err(|error| error.to_string())?;

        Ok("Said.".to_owned())
    }

    fn ask(&self, word: WordInput) -> Result<String, String> {
        if let Some(question) = self.open_question()? {
            return Err(format!(
                "Your question “{}” is still open. Close it with `decide` first, or add to it with `say`.",
                question.text
            ));
        }
        let question = Question::new(self.feature_id, self.task_id, self.speaker, word.text);
        self.tools
            .talk
            .ask(question, word.to)
            .map_err(|error| error.to_string())?;

        Ok("Asked. Go on with what doesn't depend on the answer, and look into the thread now and then. If nothing is left to do without it, commit what you have and end with `waiting`: you are brought back when there is an answer.".to_owned())
    }

    async fn decide(&self, input: DecisionInput) -> Result<String, String> {
        let question = self.open_question()?.ok_or_else(|| NO_OPEN_QUESTION.to_owned())?;
        let decision = Decision {
            decision: input.decision.trim().to_owned(),
            reason: input.reason.trim().to_owned(),
            rejected: String::new(),
        };
        keep_decision(&self.tools, &self.project, self.feature_id, &decision)
            .await
            .map_err(|error| format!("It couldn't be kept, so the question is still open: {error}"))?;
        let last_word = format!("Decided: {} Why: {}", decision.decision, decision.reason);
        self.tools
            .talk
            .close(&question, TalkMessage::new(self.feature_id, self.speaker, last_word))
            .map_err(|error| error.to_string())?;

        Ok("Closed, and written into the project brain.".to_owned())
    }
}

impl McpServer for ThreadServer {
    fn name(&self) -> &str {
        THREAD_SERVER
    }

    fn tools(&self) -> Vec<McpTool> {
        list_thread_tools(self.speaker)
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

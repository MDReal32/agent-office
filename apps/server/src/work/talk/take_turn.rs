use std::sync::Arc;

use super::build_reply_instructions::build_reply_instructions;
use super::build_reply_prompt::build_reply_prompt;
use super::constants::{REPLY_TIMEOUT, REPLY_TOOLS, TURN_TRIES};
use super::find_reading_folder::find_reading_folder;
use super::reply::Reply;
use super::speaker::Speaker;
use super::talk_message::TalkMessage;
use super::turn::Turn;
use crate::claude::ask_claude_through::ask_claude_through;
use crate::claude::claude_session_options::ClaudeSessionOptions;
use crate::work::flow::build_step_environment::build_step_environment;
use crate::work::flow::choose_step_agent::choose_step_agent;
use crate::work::flow::work_tools::WorkTools;
use crate::work::steps::step_access::StepAccess;
use crate::work::steps::step_host::StepHost;
use crate::work::steps::write_scope::WriteScope;

/// Has a colleague say what it has to say, or nothing, and ends its turn. It may only read.
pub async fn take_turn(tools: &WorkTools, turn: &Turn) -> Result<(), String> {
    match ask_colleague(tools, turn).await {
        Ok(reply) => keep_reply(tools, turn, reply).map_err(|error| error.to_string()),
        Err(reason) => {
            count_failure(tools, turn).map_err(|error| error.to_string())?;

            Err(reason)
        }
    }
}

async fn ask_colleague(tools: &WorkTools, turn: &Turn) -> Result<Reply, String> {
    let repository = tools
        .repositories
        .get(&turn.feature.project)
        .ok_or("the feature's project is gone")?;
    let agent = choose_step_agent(tools, turn.speaker);
    let folder = find_reading_folder(tools, repository, turn).map_err(|error| error.to_string())?;
    let is_tester = turn.speaker == Speaker::Tester;
    let allowed: &[&str] = if is_tester { &[] } else { &REPLY_TOOLS };
    let options = ClaudeSessionOptions {
        cwd: folder.clone(),
        environment: build_step_environment(&tools.agent_environment, &repository.folder.join("caches")),
        model: Some(agent.model),
        backup_model: agent.backup_model,
        effort: Some(agent.effort),
        tools: Some(allowed.iter().map(|&tool| tool.to_owned()).collect()),
        append_system_prompt: build_reply_instructions(turn.speaker, agent.instructions.as_deref()),
        output_schema: Some(Reply::schema(turn.speaker)),
        ..ClaudeSessionOptions::default()
    };
    let access = StepAccess {
        evidence: folder.clone(),
        clone: folder,
        writes: WriteScope::Nothing,
        domains: Vec::new(),
        sites: Vec::new(),
    };
    let prompt = build_reply_prompt(tools, repository, turn).map_err(|error| error.to_string())?;
    let host = Arc::new(StepHost::new(access, None));
    let answer = ask_claude_through(&tools.claude, options, host, &prompt, REPLY_TIMEOUT).await?;

    serde_json::from_value(answer).map_err(|error| error.to_string())
}

/// Nobody speaks to a question that was closed meanwhile.
fn keep_reply(tools: &WorkTools, turn: &Turn, reply: Reply) -> rusqlite::Result<()> {
    let store = &tools.talk.store;
    let question = match &turn.question {
        Some(question) => store.question(question.id)?,
        None => None,
    };
    let is_closed = question.as_ref().is_some_and(|question| !question.is_open());
    let speaks_up = turn.message.is_none();
    if !is_closed && !reply.text.trim().is_empty() {
        let to = reply.to.filter(|&to| to != turn.speaker && to != Speaker::Owner);
        let to = match &question {
            Some(question) if speaks_up && !reply.is_answer => to.or(Some(likely_to_know(question.asker))),
            _ => to,
        };
        let message = TalkMessage {
            question_id: question.as_ref().map(|question| question.id),
            to,
            ..TalkMessage::new(turn.feature.id, turn.speaker, reply.text)
        };
        tools.talk.say(message, reply.is_answer)?;
    }

    end_turn(tools, turn)
}

/// Whom the coordinator turns to when it names nobody.
fn likely_to_know(asker: Speaker) -> Speaker {
    if asker == Speaker::Builder {
        Speaker::Reviewer
    } else {
        Speaker::Builder
    }
}

fn count_failure(tools: &WorkTools, turn: &Turn) -> rusqlite::Result<()> {
    let store = &tools.talk.store;
    let tries = match (&turn.message, &turn.question) {
        (Some(message), _) => {
            store.change_message(message.id, |message| message.tries += 1)?;
            message.tries + 1
        }
        (None, Some(question)) => {
            store.change_question(question.id, |question| question.tries += 1)?;
            question.tries + 1
        }
        (None, None) => TURN_TRIES,
    };
    if tries < TURN_TRIES {
        return Ok(());
    }

    end_turn(tools, turn)
}

fn end_turn(tools: &WorkTools, turn: &Turn) -> rusqlite::Result<()> {
    let store = &tools.talk.store;
    if let Some(message) = &turn.message {
        return store.change_message(message.id, |message| message.is_due = false);
    }
    if let Some(question) = &turn.question {
        store.change_question(question.id, |question| {
            question.is_coordinator_due = false;
            question.has_coordinator_spoken = true;
        })?;
    }

    Ok(())
}

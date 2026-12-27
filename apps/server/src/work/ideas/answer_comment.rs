use super::build_idea_instructions::build_idea_instructions;
use super::build_idea_prompt::build_idea_prompt;
use super::constants::{IDEA_TRIES, NO_ANSWER};
use super::idea::Idea;
use super::idea_reply::IdeaReply;
use super::idea_word::IdeaWord;
use crate::work::flow::choose_step_agent::choose_step_agent;
use crate::work::flow::work_tools::WorkTools;
use crate::work::talk::ask_reader::ask_reader;
use crate::work::talk::constants::REPLY_TOOLS;
use crate::work::talk::reading_task::ReadingTask;
use crate::work::talk::speaker::Speaker;

/// Has the coordinator answer what the owner wrote under an idea, mostly with the idea designed anew.
pub async fn answer_comment(tools: &WorkTools, idea: &Idea) -> Result<(), String> {
    let heard = idea.words.len();
    let answer = match ask_coordinator(tools, idea).await {
        Ok(reply) => Some(reply)
            .filter(|reply| !reply.text.trim().is_empty())
            .map(|reply| IdeaWord {
                is_version: reply.is_new_version,
                ..IdeaWord::new(Speaker::Coordinator, reply.text)
            }),
        Err(reason) if idea.tries + 1 < IDEA_TRIES => return Err(reason),
        Err(reason) => {
            tracing::warn!(reason, idea = idea.id, "a comment on an idea stays without an answer");
            Some(IdeaWord::new(Speaker::Coordinator, NO_ANSWER))
        }
    };

    tools
        .ideas
        .answer(idea.id, heard, answer)
        .map_err(|error| error.to_string())
}

async fn ask_coordinator(tools: &WorkTools, idea: &Idea) -> Result<IdeaReply, String> {
    let repository = tools
        .repositories
        .get(&idea.project)
        .ok_or("the idea's project is gone")?;
    repository.refresh().await.map_err(|error| error.to_string())?;
    let agent = choose_step_agent(tools, &idea.project, Speaker::Coordinator, None);
    let task = ReadingTask {
        folder: repository.hub(),
        allowed: &REPLY_TOOLS,
        instructions: build_idea_instructions(agent.instructions.as_deref()),
        schema: IdeaReply::schema(),
        prompt: build_idea_prompt(repository, idea),
        agent,
    };

    serde_json::from_value(ask_reader(tools, repository, task).await?).map_err(|error| error.to_string())
}

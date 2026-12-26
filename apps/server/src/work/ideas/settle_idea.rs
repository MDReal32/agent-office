use super::constants::IDEA_TRIES;
use super::idea::Idea;
use super::idea_state::IdeaState;
use super::idea_word::IdeaWord;
use super::write_request::write_request;
use crate::work::flow::change_brain::change_brain;
use crate::work::flow::step_error::StepError;
use crate::work::flow::work_tools::WorkTools;
use crate::work::talk::speaker::Speaker;
use crate::work::tasks::decision::Decision;
use crate::work::tasks::feature::Feature;
use crate::work::tasks::platform_task::PlatformTask;

/// Does what the owner's verdict asks of the office. Broken off anywhere, it can be done again.
pub async fn settle_idea(tools: &WorkTools, idea: &Idea) -> Result<(), StepError> {
    let word = match idea.state {
        IdeaState::Approved => Some(queue_idea(tools, idea).await?),
        IdeaState::Rejected => {
            remember_refusal(tools, idea).await?;
            None
        }
        IdeaState::Open | IdeaState::Dropped => return Ok(()),
    };

    Ok(tools.ideas.settle(idea.id, word)?)
}

/// Makes the idea a feature and its ticket, and answers what to say about it in the post.
async fn queue_idea(tools: &WorkTools, idea: &Idea) -> Result<IdeaWord, StepError> {
    let known = match idea.feature_id {
        Some(id) => tools.store.feature(id)?,
        None => None,
    };
    let feature = match known {
        Some(feature) => feature,
        None => {
            let request = Feature::new(&idea.project, &write_request(idea));
            let feature = Feature {
                title: idea.title.clone(),
                ..request
            };
            let feature = tools.ideas.store.add_feature_of(idea.id, feature)?;
            tools.ideas.moved.notify_one();

            feature
        }
    };
    let text = match make_ticket(tools, idea, &feature).await {
        Ok(Some(ticket)) => format!("On it, it's #{} now: {}", feature.id, ticket.url),
        Ok(None) => format!("On it, it's #{} now.", feature.id),
        Err(reason) if idea.tries + 1 < IDEA_TRIES => return Err(StepError::Unavailable(reason)),
        Err(reason) => {
            tracing::warn!(
                reason,
                "an approved idea can't be written down in the project's task platform"
            );
            format!(
                "On it, it's #{} now. I couldn't make a ticket for it, the task platform doesn't let me.",
                feature.id
            )
        }
    };

    Ok(IdeaWord::new(Speaker::Coordinator, text))
}

async fn make_ticket(tools: &WorkTools, idea: &Idea, feature: &Feature) -> Result<Option<PlatformTask>, String> {
    if feature.ticket.is_some() {
        return Ok(feature.ticket.clone());
    }
    let Some(repository) = tools.repositories.get(&feature.project) else {
        return Ok(None);
    };
    let ticket = tools
        .platform
        .add(repository, &idea.title, &write_request(idea))
        .await?;
    tools
        .store
        .change_feature(feature.id, |feature| feature.ticket.clone_from(&ticket))
        .map_err(|error| error.to_string())?;

    Ok(ticket)
}

async fn remember_refusal(tools: &WorkTools, idea: &Idea) -> Result<(), StepError> {
    let (Some(repository), Some(reason)) = (tools.repositories.get(&idea.project), &idea.reason) else {
        return Ok(());
    };
    let decision = Decision {
        decision: format!("The owner turned down the idea “{}”.", idea.title),
        reason: reason.clone(),
        rejected: String::new(),
    };
    let today = tools.today();
    repository.refresh().await?;

    change_brain(repository, "docs: note an idea the owner turned down", |brain| {
        brain.add_decision(&today, &decision);
    })
    .await
}

use crate::work::flow::work_tools::WorkTools;
use crate::work::repository::project_repository::ProjectRepository;
use crate::work::tasks::feature::Feature;

/// Closes the ticket an approved idea got, once the owner released it.
pub async fn finish_ticket(tools: &WorkTools, repository: &ProjectRepository, feature: &Feature) {
    let Some(ticket) = &feature.ticket else {
        return;
    };
    if let Err(reason) = tools.platform.finish(repository, ticket).await {
        tracing::warn!(
            reason,
            "a released idea's ticket can't be closed in the project's task platform"
        );
    }
}

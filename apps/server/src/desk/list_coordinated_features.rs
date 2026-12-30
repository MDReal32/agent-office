use crate::work::controller::feature_overview::FeatureOverview;
use crate::work::flow::work_tools::WorkTools;
use crate::work::tasks::feature_state::FeatureState;

/// The features that aren't over yet in `repository`, or in the whole office without one.
pub fn list_coordinated_features(
    tools: &WorkTools,
    repository: Option<&str>,
) -> rusqlite::Result<Vec<FeatureOverview>> {
    let projects = tools.projects();
    let is_coordinated = |project: &str| {
        repository.is_none_or(|repository| {
            projects
                .offices
                .get(project)
                .is_some_and(|office| office.name == repository)
        })
    };

    Ok(tools
        .store
        .features()?
        .into_iter()
        .filter(|feature| !matches!(feature.state, FeatureState::Shipped | FeatureState::Cancelled))
        .filter(|feature| is_coordinated(&feature.project))
        .map(FeatureOverview::from)
        .collect())
}

use std::path::PathBuf;

use url::Url;

use super::constants::LOCAL_SITES;
use crate::work::repository::project_repository::ProjectRepository;
use crate::work::steps::step_access::StepAccess;
use crate::work::steps::write_scope::WriteScope;
use crate::work::tasks::task_phase::TaskPhase;
use crate::workspace::project_config::ProjectConfig;

/// What the agent of a step may write and open.
pub fn build_step_access(
    repository: &ProjectRepository,
    config: &ProjectConfig,
    phase: TaskPhase,
    clone: PathBuf,
    evidence: PathBuf,
) -> StepAccess {
    let writes = match phase {
        TaskPhase::Build | TaskPhase::Fix => WriteScope::AllBut(
            repository
                .protected_paths()
                .into_iter()
                .chain(config.qa_tests.clone())
                .collect(),
        ),
        TaskPhase::TestLocally | TaskPhase::TestAlpha | TaskPhase::TestMobile => {
            WriteScope::Only(config.qa_tests.clone())
        }
        TaskPhase::Learn | TaskPhase::Plan | TaskPhase::Review => WriteScope::Nothing,
    };
    let addresses = [
        config.app.as_ref().and_then(|app| app.url.as_deref()),
        config
            .alpha
            .as_ref()
            .filter(|_| phase.is_test())
            .map(|alpha| alpha.url.as_str()),
    ];
    let sites = LOCAL_SITES
        .iter()
        .map(|&site| site.to_owned())
        .chain(addresses.into_iter().flatten().filter_map(host_of))
        .collect();

    StepAccess {
        clone,
        evidence,
        writes,
        domains: config.domains.clone(),
        sites,
    }
}

fn host_of(address: &str) -> Option<String> {
    Url::parse(address).ok()?.host_str().map(str::to_owned)
}

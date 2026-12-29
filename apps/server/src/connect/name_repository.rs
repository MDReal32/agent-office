use std::path::Path;

use indexmap::IndexMap;

use super::github_repository::GithubRepository;
use crate::workspace::constants::REPOSITORIES_DIRECTORY;
use crate::workspace::office_config::OfficeConfig;
use crate::workspace::project_config::ProjectConfig;

/// What the office is going to call a repository, which is its folder in `repos/` too: its own name, with
/// its owner's before it when something here has that name already.
pub fn name_repository(
    home: &Path,
    config: &OfficeConfig,
    projects: &IndexMap<String, ProjectConfig>,
    repository: &GithubRepository,
) -> String {
    let name = repository.name();
    let is_taken = config.repos.contains_key(name)
        || projects.contains_key(name)
        || home.join(REPOSITORIES_DIRECTORY).join(name).exists();

    if is_taken {
        repository.full_name.replace('/', "-")
    } else {
        name.to_owned()
    }
}

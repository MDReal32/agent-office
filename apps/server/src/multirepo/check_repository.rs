use std::path::Path;

use super::constants::{GIT_DIRECTORY, GIT_LOCATION_VARIABLES};
use super::find_remote::find_remote;
use super::is_relative_address::is_relative_address;
use super::multirepo_error::MultirepoError;
use crate::programs::program_runner::ProgramRunner;
use crate::settings::environment::Environment;

/// Refuses a repository that couldn't work after the move, before anything is changed. Answers the
/// name it gets in the home.
pub async fn check_repository(
    root: &Path,
    environment: &Environment,
    programs: &ProgramRunner,
) -> Result<String, MultirepoError> {
    let unfit = |reason: &str| MultirepoError::Unfit {
        root: root.to_path_buf(),
        reason: reason.to_owned(),
    };
    if let Some(variable) = GIT_LOCATION_VARIABLES
        .iter()
        .find(|name| environment.contains_key(**name))
    {
        return Err(unfit(&format!("{variable} is set and points git elsewhere")));
    }
    let home = std::env::home_dir().and_then(|home| home.canonicalize().ok());
    if home.is_some_and(|home| home.starts_with(root)) {
        return Err(unfit("your home folder is in it"));
    }
    let name = root
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| unfit("its folder has no name git can write down"))?;
    if !root.join(GIT_DIRECTORY).symlink_metadata()?.is_dir() {
        return Err(unfit(
            "it is a worktree or a submodule of another repository. Run it in the main checkout",
        ));
    }
    if let Some(remote) = find_remote(programs, root).await?
        && is_relative_address(&remote.url)
    {
        return Err(unfit(&format!(
            "its remote is the relative path {}, which would lead elsewhere. Make it a full one first",
            remote.url
        )));
    }

    Ok(name.to_owned())
}

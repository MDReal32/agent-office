use std::path::PathBuf;

use super::constants::{BUILD_TIMEOUT, COMMIT_VARIABLE, VERSIONS_FOLDER};
use super::prepare_update_source::prepare_update_source;
use super::update_error::UpdateError;
use crate::work::repository::project_repository::ProjectRepository;
use crate::work::steps::stop_leftover_programs::stop_leftover_programs;
use crate::workspace::update_config::UpdateConfig;

/// Builds the office of `commit` with little priority, so the machine stays usable, and answers where
/// the program is. It must say itself that it is of that commit. Nothing the build started, such as a build
/// tool's background process, stays behind.
pub async fn build_update(
    repository: &ProjectRepository,
    config: &UpdateConfig,
    commit: &str,
) -> Result<PathBuf, UpdateError> {
    let source = prepare_update_source(repository, commit).await?;
    stop_leftover_programs(&source).await;
    let command = format!("export {COMMIT_VARIABLE}={commit}\n{}", config.build);
    let build = repository
        .programs
        .run("nice", &["-n", "10", "sh", "-e", "-c", &command], &source);
    let built = tokio::time::timeout(BUILD_TIMEOUT, build).await;
    stop_leftover_programs(&source).await;
    built.map_err(|_| UpdateError::Overdue)?.map_err(UpdateError::Build)?;

    let made = source.join(&config.executable);
    if !made.is_file() {
        return Err(UpdateError::NoExecutable(config.executable.clone()));
    }
    let folder = repository.folder.join(VERSIONS_FOLDER).join(commit);
    std::fs::create_dir_all(&folder)?;
    let executable = folder.canonicalize()?.join("agent-office");
    let unfinished = folder.join("agent-office.new");
    std::fs::copy(&made, &unfinished)?;
    std::fs::rename(&unfinished, &executable)?;
    let version = repository
        .programs
        .run(
            "sh",
            &["-c", "\"$0\" --version", &executable.display().to_string()],
            &folder,
        )
        .await
        .map_err(UpdateError::Build)?;
    if !version.contains(commit) {
        return Err(UpdateError::OtherVersion(commit.to_owned()));
    }

    Ok(executable)
}

use std::path::Path;

use super::constants::{COMMIT_ARGUMENTS, ISSUE_ARGUMENTS, REPOSITORY_ARGUMENTS};
use super::project_history::ProjectHistory;
use crate::programs::constants::{GIT, GITHUB_CLI};
use crate::programs::program_error::ProgramError;
use crate::programs::program_runner::ProgramRunner;

/// Reads the history for the study, whose own session runs no programs.
pub async fn read_project_history(
    programs: &ProgramRunner,
    workspace_root: &Path,
    repository_root: &Path,
) -> ProjectHistory {
    let (repository, commits, issues) = tokio::join!(
        programs.run(GITHUB_CLI, &REPOSITORY_ARGUMENTS, repository_root),
        programs.run(GIT, &COMMIT_ARGUMENTS, repository_root),
        programs.run(GITHUB_CLI, &ISSUE_ARGUMENTS, repository_root),
    );

    let folder = repository_root.strip_prefix(workspace_root).unwrap_or(repository_root);

    ProjectHistory {
        folder: folder.to_string_lossy().into_owned(),
        repository: known(repository),
        commits: known(commits),
        issues: known(issues),
    }
}

fn known(answer: Result<String, ProgramError>) -> Option<String> {
    answer
        .inspect_err(|error| tracing::warn!(%error, "the company brief goes without a part of the project's history"))
        .ok()
        .filter(|text| !text.is_empty())
}

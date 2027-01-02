use std::path::Path;

use super::constants::REPOSITORY_FIELDS;
use super::github_repository::GithubRepository;
use crate::programs::constants::GITHUB_CLI;
use crate::programs::program_runner::ProgramRunner;

/// Every repository of whoever the GitHub CLI is signed in as on this machine, their organizations' included.
pub async fn list_github_repositories(
    programs: &ProgramRunner,
    host: &str,
    directory: &Path,
) -> Result<Vec<GithubRepository>, String> {
    let args = [
        "api",
        "--hostname",
        host,
        "--paginate",
        "user/repos?per_page=100",
        "--jq",
        REPOSITORY_FIELDS,
    ];
    let listed = programs
        .run(GITHUB_CLI, &args, directory)
        .await
        .map_err(|error| error.to_string())?;

    listed
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| serde_json::from_str(line).map_err(|error| format!("its answer can't be read: {error}")))
        .collect()
}

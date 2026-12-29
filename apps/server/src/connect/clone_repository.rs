use std::path::Path;

use super::connect_error::ConnectError;
use super::connection::Connection;
use crate::multirepo::run_git::run_git;
use crate::programs::program_runner::ProgramRunner;
use crate::workspace::constants::REPOSITORIES_DIRECTORY;

/// Clones the repository into the home's `repos/` with the GitHub CLI's sign-in, which the clone goes on
/// using. Answers the commit it is at.
pub async fn clone_repository(
    programs: &ProgramRunner,
    home: &Path,
    host: &str,
    connection: &Connection,
) -> Result<String, ConnectError> {
    let folder = format!("{REPOSITORIES_DIRECTORY}/{}", connection.name);
    let helper = format!("credential.https://{host}.helper");
    let forget_others = format!("{helper}=");
    let ask_cli = format!("{helper}=!gh auth git-credential");
    let clone = [
        "clone",
        "--quiet",
        "--config",
        &forget_others,
        "--config",
        &ask_cli,
        "--",
        &connection.clone_address(),
        &folder,
    ];
    run_git(programs, &clone, home).await?;

    run_git(programs, &["rev-parse", "--verify", "HEAD"], &home.join(&folder))
        .await
        .map_err(|_| ConnectError::Empty)
}

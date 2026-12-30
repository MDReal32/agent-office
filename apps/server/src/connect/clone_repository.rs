use std::path::Path;

use super::connect_error::ConnectError;
use super::connection::Connection;
use super::constants::GIVE_UP_ON_SILENCE;
use super::describe_clone_failure::describe_clone_failure;
use crate::multirepo::run_git::run_git;
use crate::programs::program_runner::ProgramRunner;
use crate::workspace::constants::REPOSITORIES_DIRECTORY;

/// Clones the repository into the home's `repos/` with the GitHub CLI's sign-in, which the clone goes on
/// using. Answers the commit it is at. Git works inside the new folder, so that what it leaves running
/// there is found when the clone is broken off.
pub async fn clone_repository(
    programs: &ProgramRunner,
    home: &Path,
    host: &str,
    connection: &Connection,
) -> Result<String, ConnectError> {
    let folder = home.join(REPOSITORIES_DIRECTORY).join(&connection.name);
    std::fs::create_dir(&folder)?;
    let helper = format!("credential.https://{host}.helper");
    let forget_others = format!("{helper}=");
    let ask_cli = format!("{helper}=!gh auth git-credential");
    let address = connection.clone_address();
    let mut clone = GIVE_UP_ON_SILENCE.to_vec();
    clone.extend([
        "clone",
        "--quiet",
        "--config",
        &forget_others,
        "--config",
        &ask_cli,
        "--",
        &address,
        ".",
    ]);
    run_git(programs, &clone, &folder).await.map_err(|error| {
        tracing::warn!(repository = connection.github, %error, "the clone failed");
        ConnectError::Clone(describe_clone_failure(&error))
    })?;

    run_git(programs, &["rev-parse", "--verify", "HEAD"], &folder)
        .await
        .map_err(|_| ConnectError::Empty)
}

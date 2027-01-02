use std::path::Path;

use tokio::process::Command;

use super::package_manager::PackageManager;
use super::setup_error::SetupError;
use crate::settings::environment::Environment;

/// Adds the office to the workspace's dev dependencies with its package manager, showing the package
/// manager's own output. Package managers are batch files on Windows, which only its shell runs.
pub async fn install_office_package(
    workspace_root: &Path,
    manager: PackageManager,
    package: &str,
    is_monorepo: bool,
    environment: &Environment,
) -> Result<(), SetupError> {
    let mut args = manager.add_dev_dependency_args(is_monorepo);
    args.push(package);
    let command = format!("{} {}", manager.program(), args.join(" "));
    let failed = |ended: String| SetupError::Install {
        command: command.clone(),
        ended,
    };
    let mut install = if cfg!(windows) {
        let mut shell = Command::new("cmd");
        shell.args(["/C", manager.program()]);
        shell
    } else {
        Command::new(manager.program())
    };
    let status = install
        .args(&args)
        .current_dir(workspace_root)
        .envs(environment)
        .status()
        .await
        .map_err(|error| failed(error.to_string()))?;
    if !status.success() {
        return Err(failed(status.to_string()));
    }

    Ok(())
}

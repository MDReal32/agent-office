use std::path::Path;

use crate::settings::environment::Environment;
use crate::setup::add_office_scripts::add_office_scripts;
use crate::setup::constants::{
    DEPENDENCIES_DIRECTORY, DEPENDENCIES_IGNORE_LINES, OFFICE_PACKAGE_NAME, OFFICE_PACKAGE_VARIABLE, OFFICE_VERSION,
    PACKAGE_MANIFEST_FILE,
};
use crate::setup::create_workspace_manifest::create_workspace_manifest;
use crate::setup::detect_package_manager::detect_package_manager;
use crate::setup::find_start_command::find_start_command;
use crate::setup::ignore_in_git::ignore_in_git;
use crate::setup::install_office_package::install_office_package;
use crate::setup::is_monorepo_root::is_monorepo_root;
use crate::setup::prompter::Prompter;
use crate::setup::read_json_object::read_json_object;
use crate::setup::setup_error::SetupError;
use crate::setup::tone::Tone;
use crate::setup::write_json_object::write_json_object;

/// Installs the office into the workspace as a dev dependency, with the workspace's package manager,
/// and adds its scripts, so everyone who clones the workspace runs the same version. Answers the
/// command that starts it.
pub async fn install_office_locally(
    prompter: &mut impl Prompter,
    workspace_root: &Path,
    environment: &Environment,
) -> Result<String, SetupError> {
    if create_workspace_manifest(workspace_root)? {
        prompter.say(Tone::Success, "Created a package.json to hold the office")?;
    }

    let file = workspace_root.join(PACKAGE_MANIFEST_FILE);
    let before = read_json_object(&file)?;
    let manager = detect_package_manager(workspace_root, &before);
    let installed = ["devDependencies", "dependencies"]
        .into_iter()
        .find_map(|section| before.get(section)?.get(OFFICE_PACKAGE_NAME)?.as_str());
    match installed {
        Some(version) => {
            let said = format!("Kept the workspace's {OFFICE_PACKAGE_NAME} {version}");
            prompter.say(Tone::Info, &said)?;
        }
        None => {
            let package = environment
                .get(OFFICE_PACKAGE_VARIABLE)
                .cloned()
                .unwrap_or_else(|| format!("{OFFICE_PACKAGE_NAME}@{OFFICE_VERSION}"));
            prompter.say(Tone::Info, &format!("Installing {package} with {}", manager.program()))?;
            install_office_package(
                workspace_root,
                manager,
                &package,
                is_monorepo_root(workspace_root),
                environment,
            )
            .await?;
            prompter.say(Tone::Success, "Installed the office into the workspace")?;
        }
    }

    let mut manifest = read_json_object(&file)?;
    let added = add_office_scripts(&mut manifest);
    if !added.is_empty() {
        write_json_object(&file, &manifest)?;
        let said = format!("Added to package.json's scripts: {}", added.join(", "));
        prompter.say(Tone::Success, &said)?;
    }
    if ignore_in_git(workspace_root, DEPENDENCIES_DIRECTORY, &DEPENDENCIES_IGNORE_LINES).await? {
        let said = format!("Added {DEPENDENCIES_DIRECTORY} to the workspace's .gitignore");
        prompter.say(Tone::Success, &said)?;
    }

    Ok(find_start_command(manager, &manifest))
}

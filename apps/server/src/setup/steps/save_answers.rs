use crate::database::constants::DATABASE_FILE_NAME;
use crate::database::database_error::DatabaseError;
use crate::database::open_database::open_database;
use crate::database::restrict_to_owner::restrict_to_owner;
use crate::settings::save_settings::save_settings;
use crate::setup::constants::DATABASE_IGNORE_LINES;
use crate::setup::create_office_config::create_office_config;
use crate::setup::ignore_in_git::ignore_in_git;
use crate::setup::located_workspace::LocatedWorkspace;
use crate::setup::prompter::Prompter;
use crate::setup::setup_answers::SetupAnswers;
use crate::setup::setup_error::SetupError;
use crate::setup::tone::Tone;
use crate::setup::write_github_org::write_github_org;
use crate::workspace::constants::OFFICE_CONFIG_FILE;

/// Saves the answers: the organization in the workspace's `office.yml`, which a new workspace gets
/// first, and the settings in the office's database, readable by its owner only and never in git.
pub async fn save_answers(
    prompter: &mut impl Prompter,
    workspace: &LocatedWorkspace,
    answers: &SetupAnswers,
) -> Result<(), SetupError> {
    let layout = &workspace.layout;
    if workspace.is_new {
        create_office_config(&layout.config_file)?;
        prompter.say(Tone::Success, &format!("Created {OFFICE_CONFIG_FILE}"))?;
    }
    if workspace.github_org.as_deref() != Some(&answers.github_org) {
        write_github_org(&layout.config_file, &answers.github_org)?;
        let said = format!("Set {} as the organization whose members may enter", answers.github_org);
        prompter.say(Tone::Success, &said)?;
    }

    if !layout.is_home() && ignore_in_git(&layout.root, DATABASE_FILE_NAME, &DATABASE_IGNORE_LINES).await? {
        let said = format!("Added {DATABASE_FILE_NAME} to the workspace's .gitignore");
        prompter.say(Tone::Success, &said)?;
    }
    let file = &layout.database_file;
    if let Some(directory) = file.parent() {
        std::fs::create_dir_all(directory).map_err(|error| SetupError::Write {
            file: directory.to_path_buf(),
            problem: error.to_string(),
        })?;
    }
    let (mut database, _) = open_database(file).map_err(DatabaseError::from)?;
    restrict_to_owner(file)?;
    save_settings(&mut database, &answers.settings).map_err(DatabaseError::from)?;

    prompter.say(
        Tone::Success,
        &format!("Saved the settings in {DATABASE_FILE_NAME}, readable by you only"),
    )
}

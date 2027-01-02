use super::launch_error::LaunchError;
use super::read_workspace_settings::read_workspace_settings;
use crate::github::find_entrance::find_entrance;
use crate::github::find_github_app::find_github_app;
use crate::settings::environment::Environment;
use crate::settings::resolve_office_settings::resolve_office_settings;
use crate::workspace::load_office_config::load_office_config;
use crate::workspace::office_layout::OfficeLayout;

/// Refuses to start an office nobody could sign in to: it needs a GitHub App, saved by setup or given
/// by `AGENT_OFFICE_` variables, and who may enter in `office.yml`.
pub fn check_setup_finished(layout: &OfficeLayout, environment: &Environment) -> Result<(), LaunchError> {
    let settings = resolve_office_settings(&read_workspace_settings(&layout.database_file)?, environment)?;
    let config = load_office_config(&layout.config_file)?;
    if find_github_app(find_entrance(&config), &settings).is_none() {
        return Err(LaunchError::SetupUnfinished(layout.root.clone()));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::check_setup_finished;
    use crate::database::constants::DATABASE_FILE_NAME;
    use crate::database::open_database::open_database;
    use crate::launch::launch_error::LaunchError;
    use crate::settings::environment::Environment;
    use crate::settings::save_settings::save_settings;
    use crate::settings::saved_settings::SavedSettings;
    use crate::settings::setting_key::SettingKey;
    use crate::workspace::office_layout::OfficeLayout;

    const TEST_WORKSPACE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/testing/workspace");

    fn copy_directory(from: &Path, to: &Path) {
        std::fs::create_dir_all(to).unwrap();
        for entry in std::fs::read_dir(from).unwrap() {
            let entry = entry.unwrap();
            let target = to.join(entry.file_name());
            if entry.file_type().unwrap().is_dir() {
                copy_directory(&entry.path(), &target);
            } else {
                std::fs::copy(entry.path(), target).unwrap();
            }
        }
    }

    fn create_workspace() -> tempfile::TempDir {
        let workspace = tempfile::tempdir().unwrap();
        copy_directory(Path::new(TEST_WORKSPACE), workspace.path());
        workspace
    }

    #[test]
    fn refuses_a_workspace_setup_never_ran_in_without_creating_its_database() {
        let workspace = create_workspace();

        let error =
            check_setup_finished(&OfficeLayout::of_workspace(workspace.path()), &Environment::new()).unwrap_err();

        assert!(matches!(error, LaunchError::SetupUnfinished(_)));
        assert!(!workspace.path().join(DATABASE_FILE_NAME).exists());
    }

    #[test]
    fn accepts_the_github_app_setup_saved() {
        let workspace = create_workspace();
        let (mut connection, _) = open_database(&workspace.path().join(DATABASE_FILE_NAME)).unwrap();
        let settings = SavedSettings::from([
            (SettingKey::GithubClientId, "Iv1.app".to_owned()),
            (SettingKey::GithubClientSecret, "secret".to_owned()),
        ]);
        save_settings(&mut connection, &settings).unwrap();
        drop(connection);

        assert!(check_setup_finished(&OfficeLayout::of_workspace(workspace.path()), &Environment::new()).is_ok());
    }

    #[test]
    fn accepts_a_github_app_given_by_the_office_variables() {
        let workspace = create_workspace();
        let environment = Environment::from([
            ("AGENT_OFFICE_GITHUB_CLIENT_ID".to_owned(), "Iv1.app".to_owned()),
            ("AGENT_OFFICE_GITHUB_CLIENT_SECRET".to_owned(), "secret".to_owned()),
        ]);

        assert!(check_setup_finished(&OfficeLayout::of_workspace(workspace.path()), &environment).is_ok());
    }
}

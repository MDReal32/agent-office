use super::end_office::end_office;
use super::launch_error::LaunchError;
use crate::workspace::find_office_layout::find_office_layout;
use crate::workspace::is_office_home::is_office_home;
use crate::workspace::office_layout::OfficeLayout;
use crate::workspace::workspace_error::WorkspaceError;

/// `agent-office stop`: ends the office of the folder it runs in, also while it connects a repository. Answers what to tell the person.
pub async fn stop_office() -> Result<String, LaunchError> {
    let current_directory = std::env::current_dir().map_err(LaunchError::CurrentDirectory)?;
    let layout = match find_office_layout(&current_directory) {
        Err(WorkspaceError::Migrating(home)) if is_office_home(&home) => OfficeLayout::of_home(&home, None),
        found => found?,
    };
    let told = if end_office(&layout).await? {
        "The office stopped."
    } else {
        "No office is running in this workspace."
    };

    Ok(told.to_owned())
}

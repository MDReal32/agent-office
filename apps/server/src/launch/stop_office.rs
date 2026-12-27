use super::end_office::end_office;
use super::launch_error::LaunchError;
use crate::workspace::find_office_layout::find_office_layout;

/// `agent-office stop`: ends the office of the folder it runs in. Answers what to tell the person.
pub async fn stop_office() -> Result<String, LaunchError> {
    let current_directory = std::env::current_dir().map_err(LaunchError::CurrentDirectory)?;
    let layout = find_office_layout(&current_directory)?;
    let told = if end_office(&layout).await? {
        "The office stopped."
    } else {
        "No office is running in this workspace."
    };

    Ok(told.to_owned())
}

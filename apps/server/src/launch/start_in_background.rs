use super::launch_error::LaunchError;
use super::launch_options::LaunchOptions;
use super::open_office_in_background::open_office_in_background;
use crate::settings::read_environment::read_environment;
use crate::workspace::find_office_layout::find_office_layout;

/// `agent-office start`: starts the office of the folder it runs in as a process of its own. Answers
/// what to tell the person.
pub async fn start_in_background(options: LaunchOptions) -> Result<String, LaunchError> {
    let current_directory = std::env::current_dir().map_err(LaunchError::CurrentDirectory)?;
    let layout = find_office_layout(&current_directory)?;

    open_office_in_background(&layout, &read_environment(), options).await
}

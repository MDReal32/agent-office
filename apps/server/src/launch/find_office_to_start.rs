use super::launch_error::LaunchError;
use crate::multirepo::put_back_unfinished::put_back_unfinished;
use crate::workspace::find_office_layout::find_office_layout;
use crate::workspace::office_layout::OfficeLayout;

/// The office of the folder it runs in, put right first when connecting a repository was cut short there.
pub fn find_office_to_start() -> Result<OfficeLayout, LaunchError> {
    let current_directory = std::env::current_dir().map_err(LaunchError::CurrentDirectory)?;
    let put_back =
        put_back_unfinished(&current_directory).map_err(|error| LaunchError::Repositories(Box::new(error)))?;
    if let Some(root) = put_back {
        tracing::warn!(root = %root.display(), "a change of the office's repositories was cut short, so it was taken back");
    }

    Ok(find_office_layout(&current_directory)?)
}

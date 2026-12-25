use super::bring_claude_code::bring_claude_code;
use super::check_setup_finished::check_setup_finished;
use super::launch_error::LaunchError;
use super::listen_address::listen_address;
use super::office_listener::OfficeListener;
use super::office_lock::OfficeLock;
use super::open_in_browser::open_in_browser;
use super::open_office_state::open_office_state;
use super::serve_office::serve_office;
use super::wait_for_shutdown::wait_for_shutdown;
use crate::app::build_office_router::build_office_router;
use crate::app::start_office_tasks::start_office_tasks;
use crate::page::find_page_source::find_page_source;
use crate::settings::read_environment::read_environment;
use crate::workspace::find_workspace_root::find_workspace_root;

/// Starts the office in the workspace it runs in, once setup has finished there, on the address the
/// settings give, and opens it in the default browser when `open_browser` says so.
pub async fn start_office(open_browser: bool) -> Result<(), LaunchError> {
    let environment = read_environment();
    let current_directory = std::env::current_dir().map_err(LaunchError::CurrentDirectory)?;
    let workspace_root = find_workspace_root(&current_directory)?;
    check_setup_finished(&workspace_root, &environment)?;
    let home = std::env::home_dir().ok_or(LaunchError::NoHome)?;
    let lock = OfficeLock::take(&workspace_root, &home)
        .map_err(LaunchError::RunDirectory)?
        .ok_or_else(|| LaunchError::AlreadyRunning(workspace_root.clone()))?;
    let claude_executable = bring_claude_code().await?;
    let state = open_office_state(&workspace_root, &environment, claude_executable, &home)?;
    start_office_tasks(&state)?;
    let office_url = state.settings.office_url.clone();
    let address = listen_address(&office_url).unwrap_or_else(|| office_url.clone());
    let listener = OfficeListener::bind(&address)
        .await
        .map_err(|source| LaunchError::Listen {
            address: address.clone(),
            source,
        })?;

    lock.announce(&office_url, &state.hook_key)
        .map_err(LaunchError::RunDirectory)?;
    tracing::info!(office_url, "the office is open");
    if open_browser {
        open_in_browser(&office_url);
    }

    let events = state.events.clone();
    serve_office(
        listener,
        build_office_router(state, find_page_source()),
        events,
        wait_for_shutdown(),
    )
    .await
    .map_err(|source| LaunchError::Listen { address, source })
}

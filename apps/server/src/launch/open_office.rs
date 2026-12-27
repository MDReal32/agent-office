use super::bring_claude_code::bring_claude_code;
use super::check_setup_finished::check_setup_finished;
use super::find_local_url::find_local_url;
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
use crate::settings::environment::Environment;
use crate::workspace::office_layout::OfficeLayout;

/// Runs an office until it is told to stop. `once_ready` is called when nothing can keep the office
/// from opening any more and before any agent goes to work; the office doesn't open if it fails.
pub async fn open_office(
    layout: &OfficeLayout,
    environment: &Environment,
    open_browser: bool,
    once_ready: impl FnOnce() -> Result<(), LaunchError>,
) -> Result<(), LaunchError> {
    check_setup_finished(layout, environment)?;
    let home = std::env::home_dir().ok_or(LaunchError::NoHome)?;
    let lock = OfficeLock::take(layout, &home)
        .map_err(LaunchError::RunDirectory)?
        .ok_or_else(|| LaunchError::AlreadyRunning(layout.root.clone()))?;
    let claude_executable = bring_claude_code().await?;
    let state = open_office_state(layout, environment, claude_executable, &home)?;
    let office_url = state.settings.office_url.clone();
    let local_url = find_local_url(&office_url);
    let address = listen_address(&office_url).unwrap_or_else(|| office_url.clone());
    let mut listener = OfficeListener::bind(&address)
        .await
        .map_err(|source| LaunchError::Listen {
            address: address.clone(),
            source,
        })?;
    if local_url != office_url {
        let local_address = listen_address(&local_url).unwrap_or_else(|| local_url.clone());
        let local_listener = OfficeListener::bind(&local_address)
            .await
            .map_err(|source| LaunchError::Listen {
                address: local_address,
                source,
            })?;
        listener.join(local_listener);
    }
    once_ready()?;
    start_office_tasks(&state)?;

    lock.announce(&local_url, &state.hook_key)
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

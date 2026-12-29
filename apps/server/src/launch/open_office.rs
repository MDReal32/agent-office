use super::bring_claude_code::bring_claude_code;
use super::check_setup_finished::check_setup_finished;
use super::describe_addresses::describe_addresses;
use super::find_local_url::find_local_url;
use super::launch_error::LaunchError;
use super::launch_options::LaunchOptions;
use super::listen_at_urls::listen_at_urls;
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
    options: LaunchOptions,
    once_ready: impl FnOnce() -> Result<(), LaunchError>,
) -> Result<(), LaunchError> {
    check_setup_finished(layout, environment)?;
    let home = std::env::home_dir().ok_or(LaunchError::NoHome)?;
    let lock = OfficeLock::take(layout, &home)
        .map_err(LaunchError::RunDirectory)?
        .ok_or_else(|| LaunchError::AlreadyRunning(layout.root.clone()))?;
    let claude_executable = bring_claude_code().await?;
    let state = open_office_state(layout, environment, claude_executable, &home, options)?;
    let office_url = state.settings.office_url.clone();
    let local_url = find_local_url(&office_url);
    let addresses = describe_addresses(&office_url, &state.settings.network_urls, options);
    let listener = listen_at_urls(state.settings.urls().chain([local_url.as_str()])).await?;
    once_ready()?;
    start_office_tasks(&state, &home)?;

    lock.announce(&local_url, &state.hook_key)
        .map_err(LaunchError::RunDirectory)?;
    println!("\n{addresses}\n");
    if options.open_browser {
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
    .map_err(|source| LaunchError::Listen {
        address: office_url,
        source,
    })
}

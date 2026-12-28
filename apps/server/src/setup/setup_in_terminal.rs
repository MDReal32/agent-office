use super::office_source::OfficeSource;
use super::run_setup::run_setup;
use super::setup_context::SetupContext;
use super::setup_error::SetupError;
use super::terminal::terminal_prompter::TerminalPrompter;
use crate::github::build_github_endpoints::build_github_endpoints;
use crate::launch::open_in_browser::open_in_browser;
use crate::settings::read_environment::read_environment;
use crate::settings::read_time_zone::read_time_zone;
use crate::work::discord::constants::DISCORD_API;

const TITLE: &str = "Agent office setup";

/// `agent-office setup` in the terminal it was run in: why it ended early is the frame's last line, so
/// the error it answers was already said. Answers whether setup finished.
pub async fn setup_in_terminal() -> Result<bool, SetupError> {
    let executable = std::env::current_exe()
        .and_then(|executable| executable.canonicalize())
        .map_err(SetupError::CurrentExecutable)?;
    let context = SetupContext {
        start_directory: std::env::current_dir().map_err(SetupError::CurrentDirectory)?,
        office_source: OfficeSource::of(&executable),
        environment: read_environment(),
        time_zone: read_time_zone(),
        find_github: Box::new(build_github_endpoints),
        discord_api: DISCORD_API.to_owned(),
        open_page: Box::new(open_in_browser),
    };
    let mut prompter = TerminalPrompter::open(TITLE)?;

    match run_setup(&mut prompter, &context).await {
        Ok(start_hint) => {
            prompter.finish(&start_hint)?;
            Ok(true)
        }
        Err(error) => {
            prompter.stop(&error.to_string())?;
            Ok(false)
        }
    }
}

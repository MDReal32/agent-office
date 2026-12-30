use super::find_office_to_start::find_office_to_start;
use super::launch_error::LaunchError;
use super::launch_options::LaunchOptions;
use super::open_office::open_office;
use crate::multirepo::add_missing_submodule::add_missing_submodule;
use crate::programs::program_runner::ProgramRunner;
use crate::programs::run_program::run_program;
use crate::settings::read_environment::read_environment;

/// Starts the office of the folder it runs in, once setup has finished there, on the address the
/// settings give, and opens it as `options` say.
pub async fn start_office(options: LaunchOptions) -> Result<(), LaunchError> {
    let layout = find_office_to_start()?;
    let programs = ProgramRunner::new(|program, args, directory| Box::pin(run_program(program, args, directory)));
    if let Err(error) = add_missing_submodule(&layout, &programs).await {
        tracing::warn!(%error, "the project couldn't be added to the home as a submodule");
    }

    open_office(&layout, &read_environment(), options, || Ok(())).await
}

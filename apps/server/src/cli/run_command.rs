use std::process::ExitCode;

use super::cli_args::CliArgs;
use crate::launch::start_office::start_office;

/// Runs the command, and says why in one line when the office refuses to start.
pub async fn run_command(args: CliArgs) -> ExitCode {
    match start_office(!args.no_open).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

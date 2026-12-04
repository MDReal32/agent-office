use std::process::ExitCode;

use agent_office::cli::cli_args::CliArgs;
use agent_office::cli::run_command::run_command;
use clap::Parser;

#[tokio::main]
async fn main() -> ExitCode {
    tracing_subscriber::fmt().with_target(false).init();
    run_command(CliArgs::parse()).await
}

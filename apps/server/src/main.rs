use std::io::IsTerminal;
use std::process::ExitCode;

use agent_office::cli::cli_args::CliArgs;
use agent_office::cli::run_command::run_command;
use clap::Parser;

#[tokio::main(worker_threads = 2)]
async fn main() -> ExitCode {
    tracing_subscriber::fmt()
        .with_target(false)
        .with_ansi(std::io::stdout().is_terminal())
        .init();
    run_command(CliArgs::parse()).await
}

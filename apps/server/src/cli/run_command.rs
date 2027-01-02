use std::error::Error;
use std::process::ExitCode;

use super::cli_args::CliArgs;
use super::cli_command::CliCommand;
use super::start_logging::start_logging;
use crate::hook::report_activity::report_activity;
use crate::launch::launch_options::LaunchOptions;
use crate::launch::start_in_background::start_in_background;
use crate::launch::start_office::start_office;
use crate::launch::stop_office::stop_office;
use crate::multirepo::multirepo_error::MultirepoError;
use crate::multirepo::start_multirepo::start_multirepo;
use crate::reading::measure_reading::measure_reading;
use crate::setup::setup_in_terminal::setup_in_terminal;
use crate::update::replace_office::replace_office;

/// Runs the command and prints what it answers, or says why it refused.
pub async fn run_command(args: CliArgs) -> ExitCode {
    let options = LaunchOptions {
        open_browser: !args.no_open,
        on_network: args.host,
    };
    if args.multirepo {
        return run_multirepo(&args, options).await;
    }
    let answered = match args.command {
        Some(CliCommand::Setup) => return end_setup().await,
        Some(CliCommand::Hook { office_url }) => {
            return match report_activity(&office_url).await {
                Ok(()) => ExitCode::SUCCESS,
                Err(error) => refuse(&error),
            };
        }
        Some(CliCommand::Start { no_open, host }) => {
            start_logging();
            start_in_background(LaunchOptions {
                open_browser: !no_open,
                on_network: host,
            })
            .await
            .map(Some)
        }
        Some(CliCommand::Replace { with, host }) => {
            start_logging();
            replace_office(&with, host).await.map(|()| None)
        }
        Some(CliCommand::Stop) => stop_office().await.map(Some),
        Some(CliCommand::Reading { days }) => {
            return match measure_reading(days) {
                Ok(report) => {
                    println!("{report}");
                    ExitCode::SUCCESS
                }
                Err(error) => refuse(&error),
            };
        }
        None => {
            start_logging();
            start_office(options).await.map(|()| None)
        }
    };

    match answered {
        Ok(answer) => {
            if let Some(answer) = answer {
                println!("{answer}");
            }
            ExitCode::SUCCESS
        }
        Err(error) => refuse(&error),
    }
}

async fn run_multirepo(args: &CliArgs, options: LaunchOptions) -> ExitCode {
    if args.command.is_some() {
        return refuse(&MultirepoError::WithCommand);
    }

    match start_multirepo(options).await {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(error) => refuse(&error),
    }
}

async fn end_setup() -> ExitCode {
    match setup_in_terminal().await {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(error) => refuse(&error),
    }
}

fn refuse(error: &dyn Error) -> ExitCode {
    eprintln!("{error}");
    ExitCode::FAILURE
}

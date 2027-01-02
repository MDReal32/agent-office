use clap::Parser;

use super::cli_command::CliCommand;
use crate::update::office_version::OFFICE_VERSION;

/// `agent-office` runs the office in the workspace it is started in, until Ctrl+C, and opens it in the
/// browser.
#[derive(Debug, Parser)]
#[command(name = "agent-office", version = OFFICE_VERSION.as_str(), about)]
pub struct CliArgs {
    #[command(subcommand)]
    pub command: Option<CliCommand>,

    /// Starts the office without opening it in the browser, for a server or a restart.
    #[arg(long)]
    pub no_open: bool,

    /// Opens the office to the local network too, at every address this machine has there.
    #[arg(long)]
    pub host: bool,

    /// Runs the office from a home that holds its repositories in folders of their own. It makes an empty
    /// folder one, and asks before it moves a repository into one.
    #[arg(long)]
    pub multirepo: bool,
}

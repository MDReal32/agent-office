use std::path::PathBuf;

use clap::Subcommand;

/// What `agent-office` does besides running the office in the terminal it was started in.
#[derive(Debug, Subcommand)]
pub enum CliCommand {
    /// Asks for the office's settings and prepares the workspace. Run it again to change them.
    Setup,
    /// Starts the office in the background, and opens it in the browser.
    Start {
        /// Starts the office without opening it in the browser.
        #[arg(long)]
        no_open: bool,
        /// Opens the office to the local network too, at every address this machine has there.
        #[arg(long)]
        host: bool,
    },
    /// Stops the office that runs in this workspace.
    Stop,
    /// Puts another version of the office in the place of the one that runs here. An office that updates
    /// itself runs it.
    #[command(hide = true)]
    Replace {
        with: PathBuf,
        #[arg(long)]
        host: bool,
    },
    /// Reports a Claude Code hook's event to an open office. The office's plugin runs it.
    #[command(hide = true)]
    Hook { office_url: String },
}

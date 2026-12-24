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
    },
    /// Stops the office that runs in this workspace.
    Stop,
}

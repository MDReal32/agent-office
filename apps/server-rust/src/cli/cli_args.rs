use clap::Parser;

/// `agent-office` starts the office in the workspace it runs in and opens it in the browser.
#[derive(Debug, Parser)]
#[command(name = "agent-office", version, about)]
pub struct CliArgs {
    /// Starts the office without opening it in the browser, for a server or a restart.
    #[arg(long)]
    pub no_open: bool,
}

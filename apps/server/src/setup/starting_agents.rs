use rust_embed::RustEmbed;

/// The agents the office ships, which setup writes into the workspace.
#[derive(RustEmbed)]
#[folder = "starting-agents/"]
pub struct StartingAgents;

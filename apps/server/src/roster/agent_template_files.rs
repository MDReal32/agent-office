use rust_embed::RustEmbed;

/// The office's agent templates, an agent file for each role.
#[derive(RustEmbed)]
#[folder = "agent-templates/roles/"]
pub struct AgentTemplateFiles;

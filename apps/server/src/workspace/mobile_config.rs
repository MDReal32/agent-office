use serde::Deserialize;

use super::program_server_config::ProgramServerConfig;

/// How the tester gets alpha's mobile app, in words, and the MCP server that works a phone or a
/// simulator.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MobileConfig {
    pub start: String,
    #[serde(default = "ProgramServerConfig::mobile")]
    pub tools: ProgramServerConfig,
}

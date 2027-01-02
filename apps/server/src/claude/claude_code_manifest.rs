use std::collections::HashMap;

use serde::Deserialize;

/// What a Claude Code release says about its executables, one for each platform.
#[derive(Debug, Deserialize)]
pub struct ClaudeCodeManifest {
    pub platforms: HashMap<String, ClaudeCodeBuild>,
}

#[derive(Debug, Deserialize)]
pub struct ClaudeCodeBuild {
    pub binary: String,
    pub checksum: String,
    pub size: u64,
}

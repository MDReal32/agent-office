use serde::Deserialize;

/// An MCP server Claude Code starts as a program of its own.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProgramServerConfig {
    pub command: String,
    #[serde(default)]
    pub args: Vec<String>,
}

impl ProgramServerConfig {
    pub fn playwright() -> Self {
        Self::of_package("@playwright/mcp@0.0.88")
    }

    pub fn mobile() -> Self {
        Self::of_package("@mobilenext/mobile-mcp@latest")
    }

    fn of_package(package: &str) -> Self {
        Self {
            command: "npx".to_owned(),
            args: vec!["-y".to_owned(), package.to_owned()],
        }
    }
}

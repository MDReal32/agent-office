use std::time::Duration;

/// A sign-in code GitHub never issued: answering it tells a known client ID and secret, which GitHub
/// refuses only for the code, from a wrong pair, which it refuses for the credentials.
pub const GITHUB_CHECK_CODE: &str = "agent-office-setup-check";

pub const GITHUB_CHECK_TIMEOUT: Duration = Duration::from_secs(10);

pub const GITHUB_ACCEPTED_ERROR: &str = "bad_verification_code";

pub const GITHUB_REFUSED_ERRORS: [&str; 2] = ["incorrect_client_credentials", "Not Found"];

pub const DATABASE_IGNORE_LINES: [&str; 3] = ["# The agent office's database", "agent-office.db", "agent-office.db-*"];

pub const DEPENDENCIES_DIRECTORY: &str = "node_modules";

pub const DEPENDENCIES_IGNORE_LINES: [&str; 2] = ["# Dependencies", "node_modules/"];

/// Markers of a Node monorepo's root: pnpm's workspace file, or a `package.json` listing workspaces.
pub const PNPM_WORKSPACE_FILE: &str = "pnpm-workspace.yaml";

pub const PACKAGE_MANIFEST_FILE: &str = "package.json";

/// The `office.yml` setup writes into a folder that has none: the coordinator, which needs no agent
/// file of its own, and no rooms yet. Setup adds the GitHub organization it asks for.
pub const STARTING_OFFICE_CONFIG: &str =
    "# How this workspace describes itself to the agent office, which reads it at start.
agents: .claude/agents

coordinator:
  agent: coordinator

rooms: {}
";

/// Claude Code's checked-in settings, where the workspace enables the office's plugin, relative to its
/// root.
pub const CLAUDE_SETTINGS_FILE: &str = ".claude/settings.json";

/// This repository doubles as the plugin's marketplace, named like the plugin.
pub const PLUGIN_MARKETPLACE: &str = "agent-office";

pub const PLUGIN_ID: &str = "agent-office@agent-office";

/// Claude Code turns on a plugin the workspace's settings enable only once the person installed it.
pub const PLUGIN_INSTALL_COMMAND: &str = "claude plugin install agent-office@agent-office --scope project";

pub const PLUGIN_NAME: &str = "agent-office";

pub const PLUGIN_DESCRIPTION: &str = "Reports every Claude Code session in the workspace to the agent office.";

/// The plugin's own npm package. Claude Code fetches it for whoever opens the workspace.
pub const PLUGIN_PACKAGE_NAME: &str = "@agent-office/plugin";

pub const MARKETPLACE_FILE: &str = ".claude-plugin/marketplace.json";

/// The office's package on npm, which provides the `agent-office` command.
pub const OFFICE_PACKAGE_NAME: &str = "@agent-office/cli";

/// The version of this executable, and so of the package it came in.
pub const OFFICE_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Installs another package than the version setup runs from, such as a packed file.
pub const OFFICE_PACKAGE_VARIABLE: &str = "AGENT_OFFICE_PACKAGE";

pub const START_SCRIPT: &str = "agent-office";

/// The scripts setup adds to the workspace. `agent-office start` leaves the office in the background,
/// so no package manager keeps running for as long as the office does.
pub const OFFICE_SCRIPTS: [(&str, &str); 3] = [
    (START_SCRIPT, "agent-office start"),
    ("agent-office:stop", "agent-office stop"),
    ("agent-office:setup", "agent-office setup"),
];

/// Describes the workspace to the office, relative to the workspace's root.
pub const OFFICE_CONFIG_FILE: &str = ".claude/office/office.yml";

/// The folder of a workspace's running office, relative to the workspace's root.
pub const RUN_DIRECTORY: &str = ".claude/office/run";

/// Describes an office home, relative to its root. Other programs have an `office.yml` too, so the
/// home's holds `HOME_KEY` or `OFFICE_KEY`.
pub const HOME_CONFIG_FILE: &str = "office.yml";

pub const HOME_KEY: &str = "multirepo";

pub const OFFICE_KEY: &str = "office";

/// Holds what a home's office knows and git doesn't: its database and the files of the running office.
pub const HOME_STATE_DIRECTORY: &str = ".state";

pub const HOME_RUN_DIRECTORY: &str = ".state/run";

/// Holds a home's repositories, a folder each.
pub const REPOSITORIES_DIRECTORY: &str = "repos";

/// Stands between a repository's name and what is its own, such as `shop:reviewer`, `REPOSITORY_SEPARATOR` in
/// `@agent-office/api`.
pub const REPOSITORY_SEPARATOR: char = ':';

/// Is there while a repository moves into a home, and after a move that was cut short.
pub const MIGRATION_DIRECTORY: &str = ".agent-office-migration";

/// What the coordinator is called where no `office.yml` says it.
pub const DEFAULT_COORDINATOR: &str = "coordinator";

pub const DEFAULT_AGENTS_PATH: &str = ".claude/agents";

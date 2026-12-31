use std::time::Duration;

/// Asked once, before a repository moves into an office home.
pub const MIGRATE_QUESTION: &str = "Do you wanna migrate this repo into multirepo?";

pub const MIGRATE_CHOICES: [&str; 2] = ["Yes", "No"];

pub const MIGRATE: usize = 0;

pub const STAY: usize = 1;

pub const JOURNAL_FILE: &str = "journal.jsonl";

pub const MIGRATION_LOCK_FILE: &str = "lock";

/// Holds a repository's entries between their old folder and their new one, so an entry named like
/// something the home has is never in the way.
pub const STAGING_DIRECTORY: &str = "staging";

/// Holds the untouched originals of the files a migration changes.
pub const BACKUP_DIRECTORY: &str = "backup";

/// Holds a copy of the database, to look into it without touching the original.
pub const PREVIEW_DIRECTORY: &str = "preview";

/// What macOS puts into any folder it shows, which makes no folder full.
pub const FINDER_FILE: &str = ".DS_Store";

/// What the system and editors put into a folder on their own, which doesn't make it a project's.
pub const UNCOUNTED_ENTRIES: [&str; 3] = [FINDER_FILE, ".idea", ".vscode"];

pub const GITIGNORE_FILE: &str = ".gitignore";

pub const GITMODULES_FILE: &str = ".gitmodules";

pub const GIT_DIRECTORY: &str = ".git";

/// What git's index calls an entry that is a commit of another repository.
pub const SUBMODULE_MODE: &str = "160000";

pub const HOME_GITIGNORE: &str = ".env\nworktrees/\n.state/\n";

/// Where a home's own rules for agents lie, each folder with the ones it is in.
pub const HOME_RULES_DIRECTORIES: [&str; 2] = [".claude", ".claude/rules"];

pub const HOME_PROJECTS_RULE_FILE: &str = ".claude/rules/projects.md";

/// Says that each repository of a home keeps its own rules, and where they are.
pub const HOME_PROJECTS_RULE: &str = include_str!("projects-rule.md");

pub const HOME_CONFIG_HEADER: &str = "# This folder is an office home: its repositories are in repos/.\n";

pub const HOME_COMMIT_MESSAGE: &str = "chore: create the office home";

pub const SUBMODULE_COMMIT_MESSAGE: &str = "chore: add the project as a submodule";

/// Git reads these before it looks at any folder, so its commands would change another repository.
pub const GIT_LOCATION_VARIABLES: [&str; 3] = ["GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE"];

/// How often a migration looks whether the agents have saved their work.
pub const SAVE_POLL: Duration = Duration::from_millis(500);

/// How much longer than the office gives its agents to save a migration waits for them.
pub const SAVE_MARGIN: Duration = Duration::from_secs(60);

pub const DATABASE_BUSY_TIMEOUT: Duration = Duration::from_secs(10);

/// How long a held migration lock is tried again before a migration counts as running.
pub const LOCK_PATIENCE: Duration = Duration::from_secs(1);

pub const LOCK_POLL: Duration = Duration::from_millis(5);

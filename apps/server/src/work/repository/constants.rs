/// The branches the office makes, beside a project's integration and alpha branches.
pub const OFFICE_BRANCH_PREFIX: &str = "agent-office/";

/// What the release pull request merges: the last commit that passed every test.
pub const RELEASE_BRANCH: &str = "agent-office/release";

/// Holds the screenshots the release pull request shows, and no code.
pub const EVIDENCE_BRANCH: &str = "agent-office/evidence";

/// What a clone calls the branches it may have to merge.
pub const CLONE_BASE_BRANCH: &str = "office/base";

pub const CLONE_INTEGRATION_BRANCH: &str = "office/integration";

pub const REMOTE: &str = "origin";

/// Keeps a repository's own hooks and helpers, which its files or an agent may have set, out of the
/// office's git calls: those run outside the agents' sandbox.
pub const SAFE_GIT_OPTIONS: [&str; 6] = [
    "-c",
    "core.hooksPath=/dev/null",
    "-c",
    "core.fsmonitor=false",
    "-c",
    "commit.gpgsign=false",
];

pub const FALLBACK_AUTHOR: (&str, &str) = ("Agent Office", "agent-office@localhost");

/// Which files no agent changes, in any project: they decide what an agent may do, what the project's
/// own pipeline runs, or what the office knows.
pub const PROTECTED_PATHS: [&str; 6] = [
    ".mcp.json",
    ".claude/settings.json",
    ".claude/settings.local.json",
    ".claude/hooks",
    ".claude/office",
    ".github",
];

/// Where the hub keeps the last commit of a step's folder. It is never pushed.
pub const KEPT_WORK: &str = "refs/office/kept/";

/// The folder in a project's own folder that holds the steps' clones.
pub const CLONES_FOLDER: &str = "tasks";

/// The folder the steps of a project share, and the file beside it that says whose work it holds.
pub const SHARED_FOLDER: &str = "shared";

pub const SHARED_FOLDER_HOLDER: &str = "shared.holder";

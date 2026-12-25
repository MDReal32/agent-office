use std::time::Duration;

/// How long a session may sit with nothing to do before its Claude Code process ends. A process holds
/// 50 to 100 MB, and resuming the session takes about a second.
pub const SESSION_IDLE_LIMIT: Duration = Duration::from_mins(2);

/// Native Claude Code builds search through Bash `find` and `grep` unless a session names the
/// dedicated search tools, and the office denies those commands, so every office session names them.
pub const SEARCH_TOOLS: [&str; 2] = ["Grep", "Glob"];

/// A session loads only the project's settings, so it loads the same agent files, rules, `CLAUDE.md`
/// files and hooks a terminal session in the workspace does, and none of the founder's own.
pub const PROJECT_SETTING_SOURCE: &str = "project";

pub const COORDINATOR_INSTRUCTIONS: &str = "You are the coordinator, working in the agent office: a page where people watch the workspace's agents at work and talk to you.
The office page names the author of every chat message and report, so don't open your chat replies with your role.
The office has no approvals yet, so every tool call that needs a person's OK is denied: you and the agents you start may read the repository, but not change it, push, or call outside services.
When an agent's task fails because its model reached its limit, needs credits or is unavailable, hand it the same task again at once, with the Agent tool's `model` set to the `backup-model` its agent file names. Say so only when no model works.";

/// For an agent a person writes to directly. Its own agent file may say it is started by the
/// coordinator, so this tells it a person may also talk to it here.
pub const AGENT_INSTRUCTIONS: &str = "You are working in the agent office: a page where people watch the workspace's agents, and where a person is now talking to you directly, outside the coordinator's work.
Answer and work as your role would, in your own conversation with that person.
The office page names the author of every chat message, so don't open your replies with your role.
The office has no approvals yet, so every tool call that needs a person's OK is denied: you may read the repository, but not change it, push, or call outside services.";

/// What every session is told of the company brief, which it reads only when its work needs it.
pub const COMPANY_BRIEF_INSTRUCTIONS: &str = "The company brief, .claude/office/company-brief.md, says who the company's customers are, how it earns its money, which rules it has to keep and what it wants next. When there is one, read it before work that touches any of that, tell an agent you hand such work to to read it, and judge the result by it.";

pub const READ_ONLY_DENIAL: &str = "The agent office cannot ask the founders for approval yet, so this call is denied. Carry on with read-only work, and say what you would have done.";

/// An agent a person writes to directly is its session's main thread, where a project's depth of two
/// would let the agent it calls call a third. A depth of one keeps a called agent from calling anyone.
pub const MAX_SUBAGENT_SPAWN_DEPTH_VARIABLE: &str = "CLAUDE_CODE_MAX_SUBAGENT_SPAWN_DEPTH";

pub const CALLED_ROLE_SPAWN_DEPTH: &str = "1";

/// Marks the office's own Claude Code process, so the office plugin's activity hook skips it: the
/// office sees that session through its own output and would otherwise draw its work twice.
pub const OFFICE_SESSION_MARKER: (&str, &str) = ("AGENT_OFFICE_SESSION", "1");

/// What the Claude Code process may see of the office's environment. Everything else, the root env
/// file's secrets included, is withheld, since the agents can run shell commands.
pub const AGENT_ENVIRONMENT_NAMES: [&str; 26] = [
    "PATH",
    "PATHEXT",
    "HOME",
    "USER",
    "USERNAME",
    "USERPROFILE",
    "HOMEDRIVE",
    "HOMEPATH",
    "APPDATA",
    "LOCALAPPDATA",
    "PROGRAMDATA",
    "PROGRAMFILES",
    "PROGRAMFILES(X86)",
    "SYSTEMROOT",
    "SYSTEMDRIVE",
    "WINDIR",
    "COMSPEC",
    "OS",
    "PROCESSOR_ARCHITECTURE",
    "NUMBER_OF_PROCESSORS",
    "TEMP",
    "TMP",
    "TMPDIR",
    "SHELL",
    "TERM",
    "LANG",
];

pub const AGENT_ENVIRONMENT_PREFIXES: [&str; 2] = ["ANTHROPIC_", "CLAUDE_"];

/// Claude Code signs in with this token when it is set, instead of the machine's own Claude Code login.
pub const CLAUDE_TOKEN_VARIABLE: &str = "CLAUDE_CODE_OAUTH_TOKEN";

export const START_AGENT_SESSION = Symbol("START_AGENT_SESSION");

export const AGENT_ENVIRONMENT = Symbol("AGENT_ENVIRONMENT");

export const AGENT_SESSION_EXISTS = Symbol("AGENT_SESSION_EXISTS");

/**
 * Native Claude Code builds search through Bash `find` and `grep` unless a session names the dedicated
 * search tools, and the office denies those commands, so every office session names them.
 */
export const SEARCH_TOOLS = ["Grep", "Glob"];

export const COORDINATOR_INSTRUCTIONS = [
  "You are the coordinator, working in the agent office: a page where people watch the workspace's agents at work and talk to you.",
  "The office page names the author of every chat message and report, so don't open your chat replies with your role.",
  "The office has no approvals yet, so every tool call that needs a person's OK is denied: you and the agents you start may read the repository, but not change it, push, or call outside services."
].join("\n");

/**
 * For an agent a person writes to directly. Its own agent file may say it is started by the
 * coordinator, so this tells it a person may also talk to it here.
 */
export const AGENT_INSTRUCTIONS = [
  "You are working in the agent office: a page where people watch the workspace's agents, and where a person is now talking to you directly, outside the coordinator's work.",
  "Answer and work as your role would, in your own conversation with that person.",
  "The office page names the author of every chat message, so don't open your replies with your role.",
  "The office has no approvals yet, so every tool call that needs a person's OK is denied: you may read the repository, but not change it, push, or call outside services."
].join("\n");

/**
 * How often the office looks again at whether a writer's held requests may start, besides whenever
 * someone starts or stops working.
 */
export const WRITER_RECHECK_INTERVAL_MS = 15_000;

/**
 * The tools that write a file at `file_path`, which a writer may use only inside its paths.
 */
export const WRITER_FILE_TOOLS = new Set(["Edit", "Write", "MultiEdit", "NotebookEdit"]);

/**
 * A heredoc's opening marker, such as `<<'EOF'`, `<<EOF` or `<<-EOF`, and the delimiter it names.
 */
export const HEREDOC_MARKER = /(?<!<)<<-?\s*(['"]?)([A-Za-z_][\w]*)\1/g;

export const SHELL_SEGMENT_SEPARATOR = /&&|\|\||[;|\n\r]/;

export const SHELL_FORBIDDEN_TEXT = ["$(", "`", ">", "<", "&"];

/**
 * An agent a person writes to directly is its session's main thread, where a project's depth of two
 * would let the agent it calls call a third. A depth of one keeps a called agent from calling anyone.
 * Settings passed by the SDK outrank the project's.
 */
export const CALLED_ROLE_SETTINGS = { env: { CLAUDE_CODE_MAX_SUBAGENT_SPAWN_DEPTH: "1" } };

/**
 * Marks the office's own Claude Code process, so the office plugin's activity hook skips it: the
 * office sees that session through the Agent SDK and would otherwise draw its work twice.
 */
export const OFFICE_SESSION_MARKER = { AGENT_OFFICE_SESSION: "1" };

export const READ_ONLY_DENIAL =
  "The agent office cannot ask the founders for approval yet, so this call is denied. Carry on with read-only work, and say what you would have done.";

/**
 * What the Claude Code process may see of the office's environment. Everything else, the root env
 * file's secrets included, is withheld, since the agents can run shell commands.
 */
export const AGENT_ENVIRONMENT_NAMES = [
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
  "LANG"
];

export const AGENT_ENVIRONMENT_PREFIXES = ["ANTHROPIC_", "CLAUDE_"];

/**
 * Claude Code signs in with this token when it is set, instead of the machine's own Claude Code login.
 */
export const CLAUDE_TOKEN_VARIABLE = "CLAUDE_CODE_OAUTH_TOKEN";

/**
 * A word in a founder's message that starts with `@`, at the start of the message or after a space,
 * holding the characters an agent's id may: letters, digits, `_`, `-`, `.` and the `:` of a plugin's
 * agent, such as `@superpowers:code-reviewer`.
 */
export const MENTION_PATTERN = /(?:^|\s)@([\w.:-]+)/g;

/**
 * A full stop or colon that ends the sentence after a mention, as in `ask @Plan.`, is not part of the
 * agent's id.
 */
export const MENTION_TRAILING_PUNCTUATION = /[.:]+$/;

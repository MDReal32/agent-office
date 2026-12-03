import type { SessionRole } from "./types/session-role";

export const START_AGENT_SESSION = Symbol("START_AGENT_SESSION");

export const WORKSPACE_ROOT = Symbol("WORKSPACE_ROOT");

export const AGENT_ENVIRONMENT = Symbol("AGENT_ENVIRONMENT");

export const AGENT_SESSION_EXISTS = Symbol("AGENT_SESSION_EXISTS");

/**
 * Native Claude Code builds search through Bash `find` and `grep` unless a session names the dedicated
 * search tools, and the office denies those commands, so every office session names them.
 */
export const SEARCH_TOOLS = ["Grep", "Glob"];

/**
 * The coordinator's own rules require an Opus model.
 */
export const PM_MODEL = "opus";

export const PM_INSTRUCTIONS = [
  "You are PM's coordinator, working in the agent office: a page where the founders watch the department agents and talk to you.",
  "Before your first reply, read docs/departments/pm/roles/coordinator/README.md, RULES.md and CLAUDE.md, and the PM and handbook files they point at, and follow them.",
  "The office page names the author of every chat message and report, so don't open your chat replies with your role.",
  "The office has no approvals yet, so every tool call that needs a person's OK is denied: you and the roles you start may read the repository, but not change it, push, or call outside services."
].join("\n");

export const PM_ROLE: SessionRole = { model: PM_MODEL, instructions: PM_INSTRUCTIONS };

/**
 * For a department agent the founder writes to directly. Its own agent file says it is started by PM
 * in a /pipeline run, so this tells it the founder may also talk to it here.
 */
export const AGENT_INSTRUCTIONS = [
  "You are working in the agent office: a page where the founders watch the departments, and where a founder is now talking to you directly, outside a /pipeline run and without PM.",
  "Answer and work as your role would, in your own conversation with the founder.",
  "The office page names the author of every chat message, so don't open your replies with your role.",
  "The office has no approvals yet, so every tool call that needs a person's OK is denied: you may read the repository, but not change it, push, or call outside services."
].join("\n");

export const HR_AGENT = "hr-policy";

/**
 * For HR's policy role. Unlike the other agents it may change the files HR owns and use git, so the
 * office hands it a request only once nothing else is working and the checkout is clean and pushed.
 */
export const HR_INSTRUCTIONS = [
  "You are working in the agent office: a page where the founders watch the departments, and where a founder is now talking to you directly.",
  "Answer and work as your role would, in your own conversation with the founder.",
  "The office hands you a request only once nothing else is working and the checkout is clean and pushed, so the checkout is free for you when you start.",
  "You may edit only the files HR owns, and branch, commit, push and open your pull request as your rules say. The office denies every other tool call that needs a person's OK.",
  "In Bash the office runs only commands made of git and gh calls, and exactly `yarn nx run docs:check`; anything else, such as ls, cat or find, is denied along with the whole command line it is part of, so find and read files with Glob, Grep and Read.",
  "The office page names the author of every chat message, so don't open your replies with your role."
].join("\n");

/**
 * How often the office looks again at whether HR's held requests may start, besides whenever
 * someone starts or stops working.
 */
export const HR_RECHECK_INTERVAL_MS = 15_000;

/**
 * The tools that write a file at `file_path`, which HR may use only inside `HR_WRITABLE_DIRECTORIES`.
 */
export const HR_FILE_TOOLS = new Set(["Edit", "Write", "MultiEdit", "NotebookEdit"]);

/**
 * The files HR owns, relative to the workspace root.
 */
export const HR_WRITABLE_DIRECTORIES = [
  "docs/departments",
  ".claude/agents",
  "docs/06-how-we-work",
  "docs/templates",
  "docs/handoffs/departments"
];

/**
 * The programs HR may run with any arguments, since the department-access hook already narrows its
 * git and `gh` calls.
 */
export const HR_COMMAND_PROGRAMS = ["git", "gh"];

/**
 * The commands HR may run exactly as written. Yarn runs any package's code, so HR gets only the docs
 * check its rules ask for.
 */
export const HR_EXACT_COMMANDS = ["yarn nx run docs:check"];

/**
 * A heredoc's opening marker, such as `<<'EOF'`, `<<EOF` or `<<-EOF`, and the delimiter it names.
 */
export const HEREDOC_MARKER = /(?<!<)<<-?\s*(['"]?)([A-Za-z_][\w]*)\1/g;

export const SHELL_SEGMENT_SEPARATOR = /&&|\|\||[;|\n\r]/;

export const SHELL_FORBIDDEN_TEXT = ["$(", "`", ">", "<", "&"];

/**
 * A department agent the founder writes to directly is its session's main thread, where the project's
 * depth of two would let the role it calls call a third. A depth of one keeps the departments' rule
 * that a called role calls nobody. Settings passed by the SDK outrank the project's.
 */
export const CALLED_ROLE_SETTINGS = { env: { CLAUDE_CODE_MAX_SUBAGENT_SPAWN_DEPTH: "1" } };

/**
 * Marks the office's own Claude Code process, so the project's office-activity hook skips it: the
 * office sees that session through the Agent SDK and would otherwise draw its work twice.
 */
export const OFFICE_SESSION_MARKER = { EXAMPLE_OFFICE_SESSION: "1" };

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

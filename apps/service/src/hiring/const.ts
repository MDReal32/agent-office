export const HR_AGENT_ID = "hr";

export const HIRES_FILE = "hires.json";

export const RUN_PROGRAM = Symbol("RUN_PROGRAM");

/**
 * How often the office looks whether a hire's pull request was merged and pulled, or closed.
 */
export const HIRE_CHECK_INTERVAL_MS = 60_000;

export const HIRE_DESCRIPTION_TIMEOUT_MS = 180_000;

export const HIRE_DESCRIPTION_MAX_TURNS = 30;

export const HIRE_DESCRIPTION_MODEL = "sonnet";

export const HIRE_DESCRIPTION_TOOLS = ["Read", "Grep", "Glob"];

export const PROGRAM_OUTPUT_MAX_BYTES = 10 * 1024 * 1024;

export const PULL_REQUEST_STATE = {
  open: "OPEN",
  closed: "CLOSED",
  merged: "MERGED"
} as const;

export const HIRE_WORKTREE_PREFIX = "agent-office-hire-";

export const HIRE_DESCRIPTION_TASK = [
  "The founders just saved a new agent in the office's editor. The office commits it on a new branch of the workspace's repository, pushes it and opens a pull request into the default branch, and you write the words for that.",
  "Read the workspace's CLAUDE.md and its rules on branches, commits and pull requests first, and follow them exactly: the branch name's form, the commit message's form and trailers, and what a pull request's description holds.",
  "branch: a new branch name, never the default branch.",
  "commitMessage: the whole commit message.",
  "title and body: the pull request's title and description, in Markdown.",
  "announcement: one or two sentences to the founders in the office chat, in your own voice, saying who you are hiring and what to check in the pull request. The office adds the pull request's link after it.",
  "Answer only in the structured output asked for. Don't change any file."
].join("\n");

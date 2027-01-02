/**
 * The ids of rooms, departments and agents edited from the page: lowercase words joined by hyphens, so
 * each is also a safe file name and YAML key.
 */
export const ROSTER_ID_PATTERN = /^[a-z0-9]+(?:-[a-z0-9]+)*$/;

/** An id also names a file and a branch, which can't be longer than a file system allows. */
export const ROSTER_ID_MAX_LENGTH = 64;

export const ROSTER_ROUTE = "roster";

/**
 * HR is built into the office: its agent can be changed, but never removed.
 */
export const HR_AGENT_ID = "hr";

export const AGENT_MODELS = ["fable", "opus", "sonnet", "haiku"] as const;

export const AGENT_EFFORTS = ["low", "medium", "high", "xhigh", "max"] as const;

export const AGENT_DRAFT_AUTHOR = {
  founder: "founder",
  claude: "claude"
} as const;

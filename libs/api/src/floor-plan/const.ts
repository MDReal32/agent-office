export const GENDER = {
  female: "female",
  male: "male"
} as const;

export const HAIR_STYLE = {
  bald: "bald",
  bun: "bun",
  curly: "curly",
  long: "long",
  ponytail: "ponytail",
  short: "short"
} as const;

/**
 * A Claude Code session outside the office sits at a lobby desk whose id is this prefix and the start
 * of the session's id, such as `session-464ad7ab`.
 */
export const SESSION_DESK_PREFIX = "session-";

/**
 * Each founder signed in to the office sits at a desk in the founders' room whose id is this prefix and
 * the name they signed in as: their GitHub login, or `root` for the root account, such as `founder-root`.
 */
export const FOUNDER_DESK_PREFIX = "founder-";

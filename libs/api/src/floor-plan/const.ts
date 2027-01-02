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
 * Each founder has a desk in the founders' room whose id is this prefix and the name they signed in as:
 * their GitHub login, such as `founder-octocat`.
 */
export const FOUNDER_DESK_PREFIX = "founder-";

/**
 * Stands between the name of a home's repository and the id of an agent or a room of its own, as in
 * `shop:reviewer`.
 */
export const REPOSITORY_SEPARATOR = ":";

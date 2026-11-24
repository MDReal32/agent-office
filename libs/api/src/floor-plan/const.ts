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

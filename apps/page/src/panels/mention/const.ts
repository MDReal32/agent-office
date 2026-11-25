/**
 * An `@` word ending where the text is cut, at its start or after a space, with the characters an
 * agent's id may hold.
 */
export const ACTIVE_MENTION_PATTERN = /(?:^|\s)@([\w.:-]*)$/;

/**
 * PM reads every chat message anyway, so it is never offered as an `@` mention.
 */
export const PM_COORDINATOR_ID = "pm-coordinator";

export const MAX_MENTION_CANDIDATES = 6;

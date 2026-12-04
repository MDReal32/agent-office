/**
 * An `@` word ending where the text is cut, at its start or after a space, with the characters an
 * agent's id may hold.
 */
export const ACTIVE_MENTION_PATTERN = /(?:^|\s)@([\w.:-]*)$/;

export const MAX_MENTION_CANDIDATES = 6;

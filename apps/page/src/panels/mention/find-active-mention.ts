import { ACTIVE_MENTION_PATTERN } from "./const";
import type { ActiveMention } from "./types/active-mention";

/**
 * The `@` word that ends at the caret, such as `dev` in `ask @dev|`, or null when the caret is not
 * in one.
 */
export const findActiveMention = (text: string, caret: number): ActiveMention | null => {
  const match = ACTIVE_MENTION_PATTERN.exec(text.slice(0, caret));
  if (!match) {
    return null;
  }

  const query = match[1] ?? "";

  return { start: caret - query.length - 1, query };
};

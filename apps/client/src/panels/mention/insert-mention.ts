import type { ActiveMention } from "./types/active-mention";

/**
 * Replaces the `@` word being typed with the chosen agent's id and a space, and says where the caret
 * goes after it.
 */
export const insertMention = (text: string, caret: number, mention: ActiveMention, agentId: string) => {
  const inserted = `@${agentId} `;

  return {
    text: text.slice(0, mention.start) + inserted + text.slice(caret).trimStart(),
    caret: mention.start + inserted.length
  };
};

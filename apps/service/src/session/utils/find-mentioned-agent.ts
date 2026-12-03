import { MENTION_PATTERN, MENTION_TRAILING_PUNCTUATION } from "../const";

/**
 * The first agent a founder's message addresses with `@<agent>`, such as `devops-engineer` in
 * `@devops-engineer check the ports`, or null when it names none of `agentIds`.
 */
export const findMentionedAgent = (text: string, agentIds: string[]) => {
  for (const [, mention = ""] of text.matchAll(MENTION_PATTERN)) {
    const agentId = mention.replace(MENTION_TRAILING_PUNCTUATION, "");
    if (agentIds.includes(agentId)) {
      return agentId;
    }
  }

  return null;
};

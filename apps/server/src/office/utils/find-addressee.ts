import { findMentionedAgent } from "../../session/utils/find-mentioned-agent";
import { ConversationNotWritableException } from "../exceptions/conversation-not-writable.exception";

/**
 * Who a founder's message is for: the agent whose conversation it was written in, or, written to PM,
 * the agent it addresses with `@<agent>`, or PM, null. A conversation the office can't write to, such
 * as a Claude Code session's outside it, is refused.
 */
export const findAddressee = (conversationId: string | null, text: string, agentIds: string[]) => {
  if (conversationId === null) {
    return findMentionedAgent(text, agentIds);
  }
  if (!agentIds.includes(conversationId)) {
    throw new ConversationNotWritableException(conversationId);
  }

  return conversationId;
};

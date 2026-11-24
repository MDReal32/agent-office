import type { ChatEntry } from "./types/chat-entry";

/**
 * The conversations the chat can show: PM's first, then each Claude Code session's in the order it
 * first spoke. PM's is null, and a session's is the id of its desk.
 */
export const listConversations = (chat: ChatEntry[]) => [
  null,
  ...new Set(chat.flatMap(({ conversationId }) => (conversationId === null ? [] : [conversationId])))
];

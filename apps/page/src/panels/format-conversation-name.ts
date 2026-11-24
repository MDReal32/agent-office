import { SESSION_DESK_PREFIX } from "@example-org/office-api";

/**
 * How the conversation picker names a conversation: `PM`, or `Claude · 464ad7ab` for a Claude Code
 * session outside the office.
 */
export const formatConversationName = (conversationId: string | null) =>
  conversationId === null ? "PM" : `Claude · ${conversationId.slice(SESSION_DESK_PREFIX.length)}`;

import { SESSION_DESK_PREFIX } from "@agent-office/api";

import type { ChatEntry } from "./types/chat-entry";

/**
 * The conversation something was last said in that the office can write to, and the coordinator's when
 * nothing has been said yet. A Claude Code session outside the office opens only when somebody picks it.
 */
export const latestConversationId = (chat: ChatEntry[]) =>
  chat.findLast(({ conversationId }) => !conversationId?.startsWith(SESSION_DESK_PREFIX))?.conversationId ?? null;

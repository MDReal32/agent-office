import type { ChatEntry } from "./types/chat-entry";

/**
 * The conversation something was last said in, PM's when nothing has been said yet.
 */
export const latestConversationId = (chat: ChatEntry[]) => chat.at(-1)?.conversationId ?? null;

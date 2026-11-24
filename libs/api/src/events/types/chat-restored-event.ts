import type { OFFICE_EVENT } from "../const";
import type { ChatMessageEvent } from "./chat-message-event";

/**
 * The chat as it stood when the office service last stopped, sent once when it starts again. Unlike
 * a `chat.message`, it is history: it starts no one's turn.
 */
export interface ChatRestoredEvent {
  type: typeof OFFICE_EVENT.chatRestored;
  messages: ChatMessageEvent[];
}

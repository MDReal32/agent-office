import type { OFFICE_EVENT } from "../const";

/**
 * `conversationId` is null for the chat with PM, and otherwise the desk id of the Claude Code session
 * outside the office the message was said in, such as `session-464ad7ab`. `imageIds` name the images
 * sent with it, which the office serves at `images/<id>`.
 */
export interface ChatMessageEvent {
  type: typeof OFFICE_EVENT.chatMessage;
  actorId: string;
  text: string;
  conversationId: string | null;
  imageIds?: string[];
}

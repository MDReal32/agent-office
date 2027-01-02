import type { ChatMessageEvent } from "@agent-office/api";

export interface ChatEntry extends Pick<ChatMessageEvent, "actorId" | "text" | "conversationId" | "imageIds"> {
  id: number;
}

import type { ChatMessageEvent } from "@example-org/office-api";

export interface ChatEntry extends Pick<ChatMessageEvent, "actorId" | "text" | "conversationId" | "imageIds"> {
  id: number;
}

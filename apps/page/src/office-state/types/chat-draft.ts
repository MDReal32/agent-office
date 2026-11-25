import type { ChatDeltaEvent } from "@example-org/office-api";

/**
 * A chat message still being written: the pieces streamed so far, until the whole message arrives.
 */
export type ChatDraft = Pick<ChatDeltaEvent, "actorId" | "text" | "conversationId">;

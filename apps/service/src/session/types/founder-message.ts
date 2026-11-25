import type { MessageImage } from "@example-org/office-api";

/**
 * `founderDeskId` is the desk of the founder who wrote the message, such as `founder-root`.
 */
export interface FounderMessage {
  founderDeskId: string;
  text: string;
  images: MessageImage[];
  conversationId: string | null;
}

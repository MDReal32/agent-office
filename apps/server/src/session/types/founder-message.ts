import type { MessageImage } from "@agent-office/api";

/**
 * `founderDeskId` is the desk of the founder who wrote the message, such as `founder-octocat`.
 */
export interface FounderMessage {
  founderDeskId: string;
  text: string;
  images: MessageImage[];
  conversationId: string | null;
}

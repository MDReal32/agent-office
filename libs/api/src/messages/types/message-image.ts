import type { ChatImageMediaType } from "./chat-image-media-type";

/**
 * An image the founder sends to PM, with its bytes as base64.
 */
export interface MessageImage {
  mediaType: ChatImageMediaType;
  data: string;
}

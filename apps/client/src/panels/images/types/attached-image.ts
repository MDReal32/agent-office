import type { MessageImage } from "@agent-office/api";

export interface AttachedImage {
  key: string;
  previewUrl: string;
  image: MessageImage;
}

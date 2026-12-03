import type { MessageImage } from "@example-org/office-api";

export interface AttachedImage {
  key: string;
  previewUrl: string;
  image: MessageImage;
}

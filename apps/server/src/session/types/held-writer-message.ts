import type { MessageImage } from "@agent-office/api";

export interface HeldWriterMessage {
  text: string;
  images: MessageImage[];
}

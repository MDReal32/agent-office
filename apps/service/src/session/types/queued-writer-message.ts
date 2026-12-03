import type { DeliverHeldMessage } from "./deliver-held-message";
import type { HeldWriterMessage } from "./held-writer-message";

export interface QueuedWriterMessage {
  message: HeldWriterMessage;
  deliver: DeliverHeldMessage;
  announced: boolean;
}

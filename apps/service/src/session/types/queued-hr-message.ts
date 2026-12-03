import type { DeliverHeldMessage } from "./deliver-held-message";
import type { HeldHrMessage } from "./held-hr-message";

export interface QueuedHrMessage {
  message: HeldHrMessage;
  deliver: DeliverHeldMessage;
  announced: boolean;
}

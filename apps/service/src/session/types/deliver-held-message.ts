import type { HeldHrMessage } from "./held-hr-message";

export type DeliverHeldMessage = (message: HeldHrMessage) => Promise<void>;

import type { HeldWriterMessage } from "./held-writer-message";

export type DeliverHeldMessage = (message: HeldWriterMessage) => Promise<void>;

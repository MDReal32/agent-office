import type { AgentDraftMessage } from "@agent-office/api";

import type { ChatEntry } from "./types/chat-entry";

/**
 * The key isn't a `randomUUID`, which browsers leave out of a page opened over plain HTTP in the local network.
 */
export const toChatEntry = (message: AgentDraftMessage) =>
  ({ key: crypto.getRandomValues(new Uint32Array(4)).join("-"), message }) satisfies ChatEntry;

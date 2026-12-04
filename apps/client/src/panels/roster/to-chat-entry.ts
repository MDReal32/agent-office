import type { AgentDraftMessage } from "@agent-office/api";

import type { ChatEntry } from "./types/chat-entry";

export const toChatEntry = (message: AgentDraftMessage) => ({ key: crypto.randomUUID(), message }) satisfies ChatEntry;

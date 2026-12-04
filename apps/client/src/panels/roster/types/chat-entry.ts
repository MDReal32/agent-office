import type { AgentDraftMessage } from "@agent-office/api";

/**
 * A message as the chat shows it, with a key of its own, since messages have no id and may repeat.
 */
export interface ChatEntry {
  key: string;
  message: AgentDraftMessage;
}

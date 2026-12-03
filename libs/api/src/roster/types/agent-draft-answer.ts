import type { AgentDraft } from "./agent-draft";

/**
 * Claude's whole agent after the person's newest message, and its reply to them.
 */
export interface AgentDraftAnswer extends AgentDraft {
  reply: string;
}

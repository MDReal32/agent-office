import type { AgentDraft } from "./agent-draft";
import type { AgentDraftMessage } from "./agent-draft-message";

/**
 * The conversation so far, ending with the person's newest message, and the agent as the form holds it
 * now, null before the first draft. `editing` is the id of the saved agent being changed, null for a
 * new one.
 */
export interface AgentDraftRequest {
  messages: AgentDraftMessage[];
  current: AgentDraft | null;
  editing: string | null;
}

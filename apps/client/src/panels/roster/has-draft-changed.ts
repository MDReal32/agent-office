import type { AgentDraft, RosterAgent } from "@agent-office/api";

import { NEW_AGENT } from "./const";

/**
 * Whether closing an agent's form would lose anything: it differs from the saved agent, or, for a new
 * one, from an empty form, so an agent Claude has drafted counts before anything is typed.
 */
export const hasDraftChanged = (draft: AgentDraft, opened: AgentDraft, existing: RosterAgent | null) =>
  draft.roomId !== opened.roomId || JSON.stringify(draft.agent) !== JSON.stringify(existing ?? NEW_AGENT);

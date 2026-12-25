import type { AgentDraft, RosterAgent } from "@agent-office/api";

import { NEW_AGENT } from "./const";

/**
 * Whether closing an agent's form would lose anything: it differs from `source`, the saved agent or the
 * template it was opened from, or, without one, from an empty form, so an agent Claude has drafted
 * counts before anything is typed.
 */
export const hasDraftChanged = (draft: AgentDraft, opened: AgentDraft, source: RosterAgent | null) =>
  draft.roomId !== opened.roomId || JSON.stringify(draft.agent) !== JSON.stringify(source ?? NEW_AGENT);

import type { ChatDraft } from "./types/chat-draft";
import type { OfficeState } from "./types/office-state";

/**
 * Drops an author's drafts, in one conversation or, without one, in all of them: their whole
 * message has arrived, or their turn is over.
 */
export const dropChatDrafts = (state: OfficeState, actorId: string, conversationId?: ChatDraft["conversationId"]) => ({
  ...state,
  drafts: state.drafts.filter(
    draft => draft.actorId !== actorId || (conversationId !== undefined && draft.conversationId !== conversationId)
  )
});

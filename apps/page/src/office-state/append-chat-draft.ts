import type { ChatDraft } from "./types/chat-draft";
import type { OfficeState } from "./types/office-state";

/**
 * Adds a streamed piece to its author's draft in its conversation, starting the draft if needed.
 */
export const appendChatDraft = (state: OfficeState, { actorId, text, conversationId }: ChatDraft) => {
  const draft = state.drafts.find(
    candidate => candidate.actorId === actorId && candidate.conversationId === conversationId
  );
  if (!draft) {
    return { ...state, drafts: [...state.drafts, { actorId, text, conversationId }] };
  }

  return {
    ...state,
    drafts: state.drafts.map(candidate => (candidate === draft ? { ...draft, text: draft.text + text } : candidate))
  };
};

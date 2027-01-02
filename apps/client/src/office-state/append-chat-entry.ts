import { stripRoleSignature } from "./strip-role-signature";
import type { ChatEntry } from "./types/chat-entry";
import type { OfficeState } from "./types/office-state";

export const appendChatEntry = (
  state: OfficeState,
  { actorId, text, conversationId, imageIds }: Omit<ChatEntry, "id">
) => ({
  ...state,
  chat: [
    ...state.chat,
    {
      id: state.chat.length,
      actorId,
      text: stripRoleSignature(text),
      conversationId,
      ...(imageIds && imageIds.length > 0 ? { imageIds } : {})
    }
  ]
});

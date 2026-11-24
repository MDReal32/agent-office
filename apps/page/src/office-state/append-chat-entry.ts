import { stripRoleSignature } from "./strip-role-signature";
import type { OfficeState } from "./types/office-state";

export const appendChatEntry = (state: OfficeState, actorId: string, text: string) => ({
  ...state,
  chat: [...state.chat, { id: state.chat.length, actorId, text: stripRoleSignature(text) }]
});

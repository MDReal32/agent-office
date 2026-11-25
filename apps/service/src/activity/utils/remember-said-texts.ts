import { type ChatMessageEvent, FOUNDER_DESK_PREFIX } from "@example-org/office-api";

import { FOUNDER_OCCUPANT } from "../../floor-plan/const";
import type { SaidText } from "../types/said-text";

/**
 * What each session last said in its current turn, read back from the chat history after a restart,
 * by its desk id: the session's latest message in its conversation, unless the founder has written
 * there since. Without it, the session's next tool call would say its latest message again.
 */
export const rememberSaidTexts = (messages: Pick<ChatMessageEvent, "actorId" | "text" | "conversationId">[]) => {
  const said = new Map<string, SaidText>();
  for (const { actorId, text, conversationId } of messages) {
    if (conversationId === null) {
      continue;
    }
    if (actorId === FOUNDER_OCCUPANT.id || actorId.startsWith(FOUNDER_DESK_PREFIX)) {
      said.delete(conversationId);
    } else if (actorId === conversationId) {
      said.set(conversationId, { messageId: null, text });
    }
  }

  return said;
};

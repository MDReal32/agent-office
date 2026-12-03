import { type ChatMessageEvent, OFFICE_EVENT, type OfficeEvent } from "@example-org/office-api";

/**
 * What of an event belongs in the chat's history: a chat message, or an agent's report to PM, which
 * the page shows in PM's chat. Nothing else outlives a restart.
 */
export const toChatRecord = (event: OfficeEvent) => {
  if (event.type === OFFICE_EVENT.chatMessage) {
    return event;
  }
  if (event.type !== OFFICE_EVENT.workFinished || event.sessionId !== null || !event.summary.trim()) {
    return null;
  }

  return {
    type: OFFICE_EVENT.chatMessage,
    actorId: event.actorId,
    text: event.summary,
    conversationId: null
  } satisfies ChatMessageEvent;
};

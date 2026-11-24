import { type ChatMessageEvent, OFFICE_EVENT } from "@example-org/office-api";

import type { ACTIVITY_EVENT } from "../const";
import type { Activity } from "../types/activity";
import type { ActivityContext } from "../types/activity-context";

type ToolUsed = Extract<Activity, { hook_event_name: typeof ACTIVITY_EVENT.toolUsed }>;

/**
 * What a session says to the founder between its tool calls, put in its conversation as it works
 * instead of only its closing text when the turn ends. Each message is said once, however many tool
 * calls follow it, and a text the session already said is not said again under another message id,
 * as when the office restarted and read it back from the chat history.
 */
export const mapSaidText = (activity: ToolUsed, deskId: string, context: ActivityContext) => {
  const { agent_id, assistant_message_id, assistant_text } = activity;
  if (agent_id || !assistant_message_id || !assistant_text?.trim()) {
    return [];
  }
  const last = context.said.get(deskId);
  if (last && (last.messageId === assistant_message_id || last.text === assistant_text)) {
    return [];
  }

  context.said.set(deskId, { messageId: assistant_message_id, text: assistant_text });
  return [
    { type: OFFICE_EVENT.chatMessage, actorId: deskId, text: assistant_text, conversationId: deskId }
  ] satisfies ChatMessageEvent[];
};

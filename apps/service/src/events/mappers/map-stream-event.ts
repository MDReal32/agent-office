import type { SDKPartialAssistantMessage } from "@anthropic-ai/claude-agent-sdk";
import { type ChatDeltaEvent, OFFICE_EVENT } from "@example-org/office-api";

import type { SessionLead } from "../types/session-lead";

/**
 * The session lead's reply as the API streams it, one piece of text at a time. Thinking, tool input
 * and every subagent's stream stay out of the chat.
 */
export const mapStreamEvent = ({ event, parent_tool_use_id }: SDKPartialAssistantMessage, lead: SessionLead) => {
  if (parent_tool_use_id !== null || event.type !== "content_block_delta" || event.delta.type !== "text_delta") {
    return [];
  }

  return [
    { type: OFFICE_EVENT.chatDelta, actorId: lead.actorId, text: event.delta.text, conversationId: lead.conversationId }
  ] satisfies ChatDeltaEvent[];
};

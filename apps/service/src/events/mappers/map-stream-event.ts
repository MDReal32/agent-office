import type { SDKPartialAssistantMessage } from "@anthropic-ai/claude-agent-sdk";
import { type ChatDeltaEvent, OFFICE_EVENT } from "@example-org/office-api";

import { PM_OCCUPANT } from "../../floor-plan/const";

/**
 * PM's reply as the API streams it, one piece of text at a time. Thinking, tool input and every
 * subagent's stream stay out of the chat.
 */
export const mapStreamEvent = ({ event, parent_tool_use_id }: SDKPartialAssistantMessage) => {
  if (parent_tool_use_id !== null || event.type !== "content_block_delta" || event.delta.type !== "text_delta") {
    return [];
  }

  return [
    { type: OFFICE_EVENT.chatDelta, actorId: PM_OCCUPANT.id, text: event.delta.text, conversationId: null }
  ] satisfies ChatDeltaEvent[];
};

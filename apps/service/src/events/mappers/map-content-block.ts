import type { OfficeEvent } from "@example-org/office-api";
import { OFFICE_EVENT } from "@example-org/office-api";

import type { AssistantReply } from "../types/assistant-reply";
import type { SessionLead } from "../types/session-lead";

type ContentBlock = AssistantReply["message"]["content"][number];

/**
 * Only the session lead's text is chat, said in the lead's conversation. A subagent's text is its
 * working notes, so it has no lead here; what it hands back arrives in its task notification instead.
 */
export const mapContentBlock = (block: ContentBlock, actorId: string, lead: SessionLead | null) => {
  if (block.type === "tool_use") {
    return [{ type: OFFICE_EVENT.workTool, actorId, tool: block.name }] satisfies OfficeEvent[];
  }

  if (block.type === "text" && lead) {
    return [
      { type: OFFICE_EVENT.chatMessage, actorId, text: block.text, conversationId: lead.conversationId }
    ] satisfies OfficeEvent[];
  }

  return [];
};

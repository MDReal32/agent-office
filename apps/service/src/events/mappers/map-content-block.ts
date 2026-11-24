import type { OfficeEvent } from "@example-org/office-api";
import { OFFICE_EVENT } from "@example-org/office-api";

import type { AssistantReply } from "../types/assistant-reply";

type ContentBlock = AssistantReply["message"]["content"][number];

/**
 * Only PM's text is chat. A subagent's text is its working notes; what it hands back arrives in its
 * task notification instead.
 */
export const mapContentBlock = (block: ContentBlock, actorId: string, isPm: boolean) => {
  if (block.type === "tool_use") {
    return [{ type: OFFICE_EVENT.workTool, actorId, tool: block.name }] satisfies OfficeEvent[];
  }

  if (block.type === "text" && isPm) {
    return [
      { type: OFFICE_EVENT.chatMessage, actorId, text: block.text, conversationId: null }
    ] satisfies OfficeEvent[];
  }

  return [];
};

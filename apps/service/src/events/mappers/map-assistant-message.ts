import type { OfficeEvent } from "@example-org/office-api";

import type { AssistantReply } from "../types/assistant-reply";
import type { MappingContext } from "../types/mapping-context";
import { mapContentBlock } from "./map-content-block";

/**
 * A message with no parent tool call is the session lead's own; any other belongs to the agent whose
 * Agent tool call it names.
 */
export const mapAssistantMessage = (message: AssistantReply, context: MappingContext) => {
  const parentToolUseId = message.parent_tool_use_id;
  if (parentToolUseId === null) {
    return message.message.content.flatMap<OfficeEvent>(block =>
      mapContentBlock(block, context.lead.actorId, context.lead)
    );
  }

  const actorId = context.tasks.occupantOfToolUse(parentToolUseId);
  return actorId ? message.message.content.flatMap<OfficeEvent>(block => mapContentBlock(block, actorId, null)) : [];
};

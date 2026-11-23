import type { OfficeEvent } from "@example-org/office-api";

import { PM_OCCUPANT } from "../../floor-plan/const";
import type { AssistantReply } from "../types/assistant-reply";
import type { MappingContext } from "../types/mapping-context";
import { mapContentBlock } from "./map-content-block";

/**
 * A message with no parent tool call is PM's own; any other belongs to the agent whose Agent tool
 * call it names.
 */
export const mapAssistantMessage = (message: AssistantReply, context: MappingContext) => {
  const parentToolUseId = message.parent_tool_use_id;
  const isPm = parentToolUseId === null;
  const actorId = parentToolUseId === null ? PM_OCCUPANT.id : context.tasks.occupantOfToolUse(parentToolUseId);
  if (!actorId) {
    return [];
  }

  return message.message.content.flatMap<OfficeEvent>(block => mapContentBlock(block, actorId, isPm));
};

import type { SDKTaskStartedMessage } from "@anthropic-ai/claude-agent-sdk";

import { OFFICE_EVENT } from "../const";
import type { MappingContext } from "../types/mapping-context";
import type { OfficeEvent } from "../types/office-event";
import type { WorkStartedEvent } from "../types/work-started-event";

export const mapTaskStarted = (message: SDKTaskStartedMessage, context: MappingContext) => {
  if (!message.subagent_type || message.ambient) {
    return [];
  }

  const { occupant, arrived } = context.seatAgent(message.subagent_type);
  context.tasks.register(message.task_id, message.tool_use_id, occupant.id);

  const started = {
    type: OFFICE_EVENT.workStarted,
    actorId: occupant.id,
    taskId: message.task_id,
    assignment: message.prompt ?? message.description
  } satisfies WorkStartedEvent;

  return arrived
    ? ([{ type: OFFICE_EVENT.occupantArrived, occupant }, started] satisfies OfficeEvent[])
    : ([started] satisfies OfficeEvent[]);
};

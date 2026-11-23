import type { SDKTaskNotificationMessage } from "@anthropic-ai/claude-agent-sdk";

import { OFFICE_EVENT } from "../const";
import type { MappingContext } from "../types/mapping-context";
import type { WorkFinishedEvent } from "../types/work-finished-event";
import { toWorkUsage } from "./to-work-usage";

export const mapTaskNotification = (message: SDKTaskNotificationMessage, context: MappingContext) => {
  const actorId = context.tasks.occupantOfTask(message.task_id);
  if (!actorId) {
    return [];
  }

  return [
    {
      type: OFFICE_EVENT.workFinished,
      actorId,
      taskId: message.task_id,
      status: message.status,
      summary: message.summary,
      usage: message.usage ? toWorkUsage(message.usage) : null
    } satisfies WorkFinishedEvent
  ];
};

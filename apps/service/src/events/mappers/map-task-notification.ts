import type { SDKTaskNotificationMessage } from "@anthropic-ai/claude-agent-sdk";
import type { WorkFinishedEvent } from "@example-org/office-api";
import { OFFICE_EVENT } from "@example-org/office-api";

import type { MappingContext } from "../types/mapping-context";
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
      usage: message.usage ? toWorkUsage(message.usage) : null,
      sessionId: context.lead.conversationId === null ? null : message.session_id
    } satisfies WorkFinishedEvent
  ];
};

import type { SDKTaskProgressMessage } from "@anthropic-ai/claude-agent-sdk";
import type { WorkProgressedEvent } from "@example-org/office-api";
import { OFFICE_EVENT } from "@example-org/office-api";

import type { MappingContext } from "../types/mapping-context";
import { toWorkUsage } from "./to-work-usage";

export const mapTaskProgress = (message: SDKTaskProgressMessage, context: MappingContext) => {
  const actorId = context.tasks.occupantOfTask(message.task_id);
  if (!actorId) {
    return [];
  }

  return [
    {
      type: OFFICE_EVENT.workProgressed,
      actorId,
      taskId: message.task_id,
      summary: message.summary ?? null,
      tool: message.last_tool_name ?? null,
      usage: toWorkUsage(message.usage)
    } satisfies WorkProgressedEvent
  ];
};

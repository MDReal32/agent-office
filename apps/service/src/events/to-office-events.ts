import type { SDKMessage } from "@anthropic-ai/claude-agent-sdk";

import { mapAssistantMessage } from "./mappers/map-assistant-message";
import { mapResultMessage } from "./mappers/map-result-message";
import { mapStreamEvent } from "./mappers/map-stream-event";
import { mapTaskNotification } from "./mappers/map-task-notification";
import { mapTaskProgress } from "./mappers/map-task-progress";
import { mapTaskStarted } from "./mappers/map-task-started";
import type { MappingContext } from "./types/mapping-context";

/**
 * Turns one SDK message into the office events it means. Messages the office does not draw yet,
 * such as hook progress or rate-limit notices, become none.
 */
export const toOfficeEvents = (message: SDKMessage, context: MappingContext) => {
  if (message.type === "assistant") {
    return mapAssistantMessage(message, context);
  }

  if (message.type === "stream_event") {
    return mapStreamEvent(message, context.lead);
  }

  if (message.type === "result") {
    return mapResultMessage(message, context.lead);
  }

  if (message.type !== "system") {
    return [];
  }

  switch (message.subtype) {
    case "task_started":
      return mapTaskStarted(message, context);
    case "task_progress":
      return mapTaskProgress(message, context);
    case "task_notification":
      return mapTaskNotification(message, context);
    default:
      return [];
  }
};

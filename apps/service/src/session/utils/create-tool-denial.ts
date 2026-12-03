import type { CanUseTool } from "@anthropic-ai/claude-agent-sdk";
import { OFFICE_EVENT } from "@example-org/office-api";

import type { OfficeEventBus } from "../../events/office-event-bus.service";
import type { TaskRegistry } from "../../events/task-registry";
import { READ_ONLY_DENIAL } from "../const";

// TODO: ask the founders through the page instead of denying, once the office has its approvals panel.
/**
 * Denies every tool call that needs a person's OK, and shows who asked: the session's lead, or the
 * subagent whose task asked.
 */
export const createToolDenial =
  (events: OfficeEventBus, tasks: TaskRegistry, leadId: string): CanUseTool =>
  async (toolName, _input, { agentID }) => {
    const actorId = agentID ? tasks.occupantOfTask(agentID) : leadId;
    events.publish({ type: OFFICE_EVENT.permissionDenied, actorId, tool: toolName });

    return { behavior: "deny", message: READ_ONLY_DENIAL };
  };

import type { OfficeEvent } from "@example-org/office-api";
import { OFFICE_EVENT } from "@example-org/office-api";

import { type ACTIVITY_EVENT, DEFAULT_SUBAGENT, HANDBACK_TOOL, SUBAGENT_TOOLS } from "../const";
import type { Activity } from "../types/activity";
import type { ActivityContext } from "../types/activity-context";
import { actorOf } from "../utils/actor-of";
import { withArrival } from "./with-arrival";

type ToolUsed = Extract<Activity, { hook_event_name: typeof ACTIVITY_EVENT.toolUsed }>;

/**
 * Shows the tool at its user's desk. A tool that starts a subagent also sets the subagent to work at
 * its own desk on the prompt it was given, and a subagent's handback is kept as its report.
 */
export const mapToolUsed = (activity: ToolUsed, context: ActivityContext) => {
  const seating = context.seatAgent(actorOf(activity));
  const events: OfficeEvent[] = withArrival(seating, [
    { type: OFFICE_EVENT.workTool, actorId: seating.occupant.id, tool: activity.tool_name }
  ]);

  if (activity.tool_name === HANDBACK_TOOL && activity.agent_id && activity.tool_input?.message) {
    context.handbacks.set(activity.agent_id, activity.tool_input.message);
  }

  if (!SUBAGENT_TOOLS.includes(activity.tool_name)) {
    return events;
  }

  const subagent = context.seatAgent(activity.tool_input?.subagent_type || DEFAULT_SUBAGENT);

  return [
    ...events,
    ...withArrival(subagent, [
      {
        type: OFFICE_EVENT.workStarted,
        actorId: subagent.occupant.id,
        taskId: activity.tool_use_id,
        assignment: activity.tool_input?.prompt ?? activity.tool_input?.description ?? ""
      }
    ])
  ];
};

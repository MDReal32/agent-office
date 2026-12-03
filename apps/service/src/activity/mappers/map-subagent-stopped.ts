import type { WorkFinishedEvent } from "@example-org/office-api";
import { OFFICE_EVENT } from "@example-org/office-api";

import type { ACTIVITY_EVENT } from "../const";
import type { Activity } from "../types/activity";
import type { ActivityContext } from "../types/activity-context";
import { withArrival } from "./with-arrival";

type SubagentStopped = Extract<Activity, { hook_event_name: typeof ACTIVITY_EVENT.subagentStopped }>;

/**
 * A subagent's report is its handback when it gave one, else its closing text. Claude Code's own
 * internal agents, such as prompt suggestions, stop with no agent type and are not shown.
 */
export const mapSubagentStopped = (activity: SubagentStopped, context: ActivityContext) => {
  if (!activity.agent_type) {
    return [];
  }

  const report = context.handbacks.get(activity.agent_id) ?? activity.last_assistant_message ?? "";
  context.handbacks.delete(activity.agent_id);
  const seating = context.seatAgent(activity.agent_type);

  return withArrival(seating, [
    {
      type: OFFICE_EVENT.workFinished,
      actorId: seating.occupant.id,
      taskId: activity.agent_id,
      status: "completed",
      summary: report,
      usage: null,
      sessionId: activity.session_id
    } satisfies WorkFinishedEvent
  ]);
};

import { OFFICE_EVENT, type PlanItem, type PlanUpdatedEvent } from "@example-org/office-api";

import { type ACTIVITY_EVENT, PLAN_TOOL } from "../const";
import type { Activity } from "../types/activity";
import type { ActivityContext } from "../types/activity-context";
import { applyPlanChange } from "../utils/apply-plan-change";

type ToolUsed = Extract<Activity, { hook_event_name: typeof ACTIVITY_EVENT.toolUsed }>;

const nextPlan = ({ tool_name, tool_input = {} }: ToolUsed, current: PlanItem[] | undefined) => {
  switch (tool_name) {
    case PLAN_TOOL.plan:
      return applyPlanChange(current ?? [], tool_input);
    case PLAN_TOOL.todos:
      return tool_input.todos ?? current;
    case PLAN_TOOL.wrapUp:
      return current?.map(item => ({ ...item, status: "completed" as const }));
    default:
      return undefined;
  }
};

/**
 * A session's task list as its plan tools change it, shown in its conversation like the desktop app
 * shows it under the latest message. Wrapping up checks every step off.
 */
export const mapPlanChange = (activity: ToolUsed, deskId: string, context: ActivityContext) => {
  if (activity.agent_id) {
    return [];
  }

  const items = nextPlan(activity, context.plans.get(activity.session_id));
  if (!items) {
    return [];
  }

  context.plans.set(activity.session_id, items);
  return [{ type: OFFICE_EVENT.planUpdated, actorId: deskId, items }] satisfies PlanUpdatedEvent[];
};

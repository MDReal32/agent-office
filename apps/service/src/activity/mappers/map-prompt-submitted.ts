import type { WorkStartedEvent } from "@example-org/office-api";
import { OFFICE_EVENT } from "@example-org/office-api";

import type { ACTIVITY_EVENT } from "../const";
import type { Activity } from "../types/activity";
import type { ActivityContext } from "../types/activity-context";
import { actorOf } from "../utils/actor-of";
import { withArrival } from "./with-arrival";

type PromptSubmitted = Extract<Activity, { hook_event_name: typeof ACTIVITY_EVENT.promptSubmitted }>;

export const mapPromptSubmitted = (activity: PromptSubmitted, context: ActivityContext) => {
  const seating = context.seatAgent(actorOf(activity));

  return withArrival(seating, [
    {
      type: OFFICE_EVENT.workStarted,
      actorId: seating.occupant.id,
      taskId: activity.prompt_id ?? activity.session_id,
      assignment: activity.prompt
    } satisfies WorkStartedEvent
  ]);
};

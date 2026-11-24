import type { WorkFinishedEvent } from "@example-org/office-api";
import { OFFICE_EVENT } from "@example-org/office-api";

import { ACTIVITY_EVENT } from "../const";
import type { Activity } from "../types/activity";
import type { ActivityContext } from "../types/activity-context";
import { actorOf } from "../utils/actor-of";
import { withArrival } from "./with-arrival";

type TurnEnded = Extract<
  Activity,
  { hook_event_name: typeof ACTIVITY_EVENT.turnStopped | typeof ACTIVITY_EVENT.turnFailed }
>;

/**
 * A session's turn ends at its own desk, with its closing text as the report, or failed when the API
 * stopped it.
 */
export const mapTurnEnded = (activity: TurnEnded, context: ActivityContext) => {
  const seating = context.seatAgent(actorOf(activity));
  const stopped = activity.hook_event_name === ACTIVITY_EVENT.turnStopped;

  return withArrival(seating, [
    {
      type: OFFICE_EVENT.workFinished,
      actorId: seating.occupant.id,
      taskId: activity.session_id,
      status: stopped ? "completed" : "failed",
      summary: stopped ? (activity.last_assistant_message ?? "") : "",
      usage: null,
      sessionId: activity.session_id
    } satisfies WorkFinishedEvent
  ]);
};

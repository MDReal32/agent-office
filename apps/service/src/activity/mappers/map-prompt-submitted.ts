import type { ChatMessageEvent, PlanUpdatedEvent, WorkStartedEvent } from "@example-org/office-api";
import { OFFICE_EVENT } from "@example-org/office-api";

import { ROOT_FOUNDER_DESK_ID } from "../../floor-plan/const";
import { type ACTIVITY_EVENT, INJECTED_PROMPT_PATTERN } from "../const";
import type { Activity } from "../types/activity";
import type { ActivityContext } from "../types/activity-context";
import { seatActor } from "../utils/seat-actor";
import { withArrival } from "./with-arrival";

type PromptSubmitted = Extract<Activity, { hook_event_name: typeof ACTIVITY_EVENT.promptSubmitted }>;

/**
 * The founder's prompt sets the session to work, is said in the session's own conversation with the
 * images sent with it, and clears the last prompt's task list. It is said from the root account's desk,
 * since a prompt typed outside the office carries no sign-in. A prompt Claude Code put in by itself,
 * such as a subagent's report, is none of these, so it shows nothing.
 */
export const mapPromptSubmitted = (activity: PromptSubmitted, context: ActivityContext) => {
  if (INJECTED_PROMPT_PATTERN.test(activity.prompt)) {
    return [];
  }

  const seating = seatActor(activity, context);
  context.said.delete(seating.occupant.id);
  const hadPlan = context.plans.delete(activity.session_id);
  const imageIds = (activity.prompt_images ?? []).map(context.saveImage);

  return withArrival(seating, [
    {
      type: OFFICE_EVENT.chatMessage,
      actorId: ROOT_FOUNDER_DESK_ID,
      text: activity.prompt,
      conversationId: seating.occupant.id,
      ...(imageIds.length > 0 ? { imageIds } : {})
    } satisfies ChatMessageEvent,
    {
      type: OFFICE_EVENT.workStarted,
      actorId: seating.occupant.id,
      taskId: activity.prompt_id ?? activity.session_id,
      assignment: activity.prompt
    } satisfies WorkStartedEvent,
    ...(hadPlan
      ? [{ type: OFFICE_EVENT.planUpdated, actorId: seating.occupant.id, items: [] } satisfies PlanUpdatedEvent]
      : [])
  ]);
};

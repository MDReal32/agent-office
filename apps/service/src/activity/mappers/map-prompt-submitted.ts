import type { ChatMessageEvent, WorkStartedEvent } from "@example-org/office-api";
import { OFFICE_EVENT } from "@example-org/office-api";

import { FOUNDER_OCCUPANT } from "../../floor-plan/const";
import { type ACTIVITY_EVENT, INJECTED_PROMPT_PATTERN } from "../const";
import type { Activity } from "../types/activity";
import type { ActivityContext } from "../types/activity-context";
import { actorOf } from "../utils/actor-of";
import { withArrival } from "./with-arrival";

type PromptSubmitted = Extract<Activity, { hook_event_name: typeof ACTIVITY_EVENT.promptSubmitted }>;

/**
 * The founder's prompt sets the session to work and is said in the session's own conversation. A
 * prompt Claude Code put in by itself, such as a subagent's report, is neither, so it shows nothing.
 */
export const mapPromptSubmitted = (activity: PromptSubmitted, context: ActivityContext) => {
  if (INJECTED_PROMPT_PATTERN.test(activity.prompt)) {
    return [];
  }

  const seating = context.seatAgent(actorOf(activity));

  return withArrival(seating, [
    {
      type: OFFICE_EVENT.chatMessage,
      actorId: FOUNDER_OCCUPANT.id,
      text: activity.prompt,
      conversationId: seating.occupant.id
    } satisfies ChatMessageEvent,
    {
      type: OFFICE_EVENT.workStarted,
      actorId: seating.occupant.id,
      taskId: activity.prompt_id ?? activity.session_id,
      assignment: activity.prompt
    } satisfies WorkStartedEvent
  ]);
};

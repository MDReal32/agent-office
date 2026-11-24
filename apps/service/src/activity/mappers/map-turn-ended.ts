import type { ChatMessageEvent, OfficeEvent, WorkFinishedEvent } from "@example-org/office-api";
import { OFFICE_EVENT } from "@example-org/office-api";

import { ACTIVITY_EVENT } from "../const";
import type { Activity } from "../types/activity";
import type { ActivityContext } from "../types/activity-context";
import { seatActor } from "../utils/seat-actor";
import { withArrival } from "./with-arrival";

type TurnEnded = Extract<
  Activity,
  { hook_event_name: typeof ACTIVITY_EVENT.turnStopped | typeof ACTIVITY_EVENT.turnFailed }
>;

/**
 * A session's turn ends at its own desk, with its closing text as the report and as its reply in the
 * session's conversation, unless it already said that text between its tool calls, or failed when the
 * API stopped it.
 */
export const mapTurnEnded = (activity: TurnEnded, context: ActivityContext) => {
  const seating = seatActor(activity, context);
  const reply =
    activity.hook_event_name === ACTIVITY_EVENT.turnStopped ? (activity.last_assistant_message ?? "") : null;
  const events: OfficeEvent[] = [];
  const alreadySaid = !activity.agent_id && context.said.get(activity.session_id)?.text === reply;
  if (!activity.agent_id) {
    context.said.delete(activity.session_id);
  }

  if (reply?.trim() && !alreadySaid) {
    events.push({
      type: OFFICE_EVENT.chatMessage,
      actorId: seating.occupant.id,
      text: reply,
      conversationId: seating.occupant.id
    } satisfies ChatMessageEvent);
  }

  events.push({
    type: OFFICE_EVENT.workFinished,
    actorId: seating.occupant.id,
    taskId: activity.session_id,
    status: reply === null ? "failed" : "completed",
    summary: reply ?? "",
    usage: null,
    sessionId: activity.session_id
  } satisfies WorkFinishedEvent);

  return withArrival(seating, events);
};

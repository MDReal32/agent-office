import type { Activity } from "../types/activity";
import type { ActivityContext } from "../types/activity-context";
import { sessionDeskId } from "./session-desk-id";

/**
 * Seats whoever did something: the subagent it happened in, by its type, or else the session at its
 * own desk.
 */
export const seatActor = ({ agent_id, agent_type, session_id }: Activity, context: ActivityContext) =>
  agent_id && agent_type ? context.seatAgent(agent_type) : context.seatSession(sessionDeskId(session_id));

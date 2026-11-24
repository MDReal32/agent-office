import type { Activity } from "../types/activity";
import { sessionDeskId } from "./session-desk-id";

/**
 * Who did something: the subagent it happened in, seated by its type, or else the session's own desk.
 */
export const actorOf = ({ agent_id, agent_type, session_id }: Activity) =>
  agent_id && agent_type ? agent_type : sessionDeskId(session_id);

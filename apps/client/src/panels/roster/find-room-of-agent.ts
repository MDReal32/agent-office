import type { RosterAgent, RosterRoom } from "@agent-office/api";

import { findRoomOfDepartment } from "./find-room-of-department";

/**
 * The id of the room the agent sits in, null for the lobby.
 */
export const findRoomOfAgent = (agent: RosterAgent, rooms: RosterRoom[]) =>
  agent.department ? (findRoomOfDepartment(rooms, agent.department)?.id ?? null) : null;

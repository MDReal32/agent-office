import type { AgentDraft, RosterAgent, RosterRoom } from "@agent-office/api";

import { findRoomOfDepartment } from "./find-room-of-department";

export const toAgentDraft = (agent: RosterAgent, rooms: RosterRoom[]) =>
  ({
    roomId: agent.department ? (findRoomOfDepartment(rooms, agent.department)?.id ?? null) : null,
    agent
  }) satisfies AgentDraft;

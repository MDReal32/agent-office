import type { AgentEdit } from "@agent-office/api";

import { findRoomOfDepartment } from "./find-room-of-department";
import { toAgentChanges } from "./to-agent-changes";
import type { SaveAgentDraftParams } from "./types/save-agent-draft-params";

/**
 * Saves a changed agent with its place in one request, so the office changes both or neither: it adds a
 * new department to the room picked for it, creates a new room, and refuses a department another room
 * holds. A new agent is hired instead: the office opens a pull request with its file and its place. A
 * room without a department is refused with what to change. An agent already in the lobby because no
 * room holds its department stays there until its department changes.
 */
export const saveAgentDraft = async ({ draft, existing, rooms, change }: SaveAgentDraftParams) => {
  const { roomId, agent } = draft;
  const department = agent.department;
  if (department === null && roomId !== null) {
    throw new Error(`Name the agent's department in the ${roomId} room, or clear the room to seat it in the lobby.`);
  }
  const staysInLobby =
    department === null || (existing?.department === department && !findRoomOfDepartment(rooms, department));
  if (roomId === null && !staysInLobby) {
    throw new Error(`Pick a room for the ${department} department.`);
  }
  if (!existing) {
    await change("/hires", "POST", draft);
    return;
  }

  await change(`/agents/${existing.id}`, "PUT", {
    roomId,
    agent: toAgentChanges(agent),
    replaces: toAgentChanges(existing)
  } satisfies AgentEdit);
};

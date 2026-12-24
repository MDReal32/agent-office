import { findRoomOfDepartment } from "./find-room-of-department";
import type { SaveAgentDraftParams } from "./types/save-agent-draft-params";

/**
 * Saves a changed agent and, first, its place: a new room is created with the agent's department, and
 * a new department is added to the room it names. A new agent is hired instead: the office opens a pull
 * request with its file and its place. A department another room holds, or a room without a
 * department, is refused with what to change. An agent already in the lobby because no room holds its
 * department stays there until its department changes.
 */
export const saveAgentDraft = async ({ draft, existing, rooms, change }: SaveAgentDraftParams) => {
  const { roomId, agent } = draft;
  const department = agent.department;
  if (department === null && roomId !== null) {
    throw new Error(`Name the agent's department in the ${roomId} room, or clear the room to seat it in the lobby.`);
  }
  const holder = department === null ? null : findRoomOfDepartment(rooms, department);
  const staysInLobby = existing?.department === department && !holder;
  if (department !== null && roomId === null && !staysInLobby) {
    throw new Error(`Pick a room for the ${department} department.`);
  }
  if (!existing) {
    await change("/hires", "POST", draft);
    return;
  }
  if (department !== null && roomId !== null) {
    if (holder && holder.id !== roomId) {
      throw new Error(`The ${department} department is in the ${holder.id} room.`);
    }
    if (!holder) {
      const room = rooms.find(({ id }) => id === roomId);
      await (room
        ? change(`/rooms/${room.id}`, "PUT", { ...room, departments: [...room.departments, department] })
        : change("/rooms", "POST", { id: roomId, departments: [department] }));
    }
  }

  const { id: _id, ...changes } = agent;
  await change(`/agents/${existing.id}`, "PUT", changes);
};

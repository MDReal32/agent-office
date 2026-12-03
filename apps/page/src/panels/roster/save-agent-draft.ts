import { findRoomOfDepartment } from "./find-room-of-department";
import type { SaveAgentDraftParams } from "./types/save-agent-draft-params";

/**
 * Saves an agent and, first, its place: a new room is created with the agent's department, and a new
 * department is added to the room it names. A department another room holds, or a room without a
 * department, is refused with what to change.
 */
export const saveAgentDraft = async ({ draft: { roomId, agent }, existing, rooms, change }: SaveAgentDraftParams) => {
  const department = agent.department;
  if (department === null && roomId !== null) {
    throw new Error(`Name the agent's department in the ${roomId} room, or clear the room to seat it in the lobby.`);
  }
  if (department !== null) {
    if (roomId === null) {
      throw new Error(`Pick a room for the ${department} department.`);
    }

    const holder = findRoomOfDepartment(rooms, department);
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
  await (existing ? change(`/agents/${existing.id}`, "PUT", changes) : change("/agents", "POST", agent));
};

import type { RosterRoom } from "@agent-office/api";

import { DepartmentTakenException } from "../../roster/exceptions/department-taken.exception";

/**
 * The room whose departments a hire changes: its room with the new department added, or a new room
 * with it, and null when the department already sits in that room or the agent has none. A department
 * another room holds is refused.
 */
export const planHireRoom = (rooms: RosterRoom[], roomId: string | null, department: string | null) => {
  if (department === null || roomId === null) {
    return null;
  }

  const holder = rooms.find(({ departments }) => departments.includes(department));
  if (holder && holder.id !== roomId) {
    throw new DepartmentTakenException(department, holder.id);
  }
  if (holder) {
    return null;
  }

  const room = rooms.find(({ id }) => id === roomId);
  return { id: roomId, departments: [...(room?.departments ?? []), department] } satisfies RosterRoom;
};

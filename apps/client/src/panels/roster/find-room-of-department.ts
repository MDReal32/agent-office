import type { RosterRoom } from "@agent-office/api";

export const findRoomOfDepartment = (rooms: RosterRoom[], department: string) =>
  rooms.find(({ departments }) => departments.includes(department)) ?? null;

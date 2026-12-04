import type { RosterRoom } from "@agent-office/api";

export const listDepartments = (rooms: RosterRoom[]) => rooms.flatMap(({ departments }) => departments);

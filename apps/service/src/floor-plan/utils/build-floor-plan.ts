import type { FloorPlan, Room } from "@example-org/office-api";

import { FOUNDER_OCCUPANT, FOUNDERS_ROOM, LOBBY_ROOM, PM_OCCUPANT } from "../const";
import type { DepartmentRole } from "../types/department-role";
import { placeAgent } from "./place-agent";
import { roomOfDepartment } from "./room-of-department";

export const buildFloorPlan = (agentNames: string[], departmentRoles: DepartmentRole[]) => {
  const roomIds = [...new Set(departmentRoles.map(({ department }) => roomOfDepartment(department)))];
  const departmentRooms = roomIds.map(id => ({ id, kind: "department" }) satisfies Room);
  const agents = agentNames.filter(name => name !== PM_OCCUPANT.id).map(name => placeAgent(name, departmentRoles));

  return {
    rooms: [...departmentRooms, FOUNDERS_ROOM, LOBBY_ROOM],
    occupants: [PM_OCCUPANT, FOUNDER_OCCUPANT, ...agents]
  } satisfies FloorPlan;
};

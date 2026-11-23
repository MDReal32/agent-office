import { FOUNDER_OCCUPANT, FOUNDERS_ROOM, LOBBY_ROOM, PM_OCCUPANT } from "../const";
import type { DepartmentRole } from "../types/department-role";
import type { FloorPlan } from "../types/floor-plan";
import type { Room } from "../types/room";
import { placeAgent } from "./place-agent";

export const buildFloorPlan = (agentNames: string[], departmentRoles: DepartmentRole[]) => {
  const departments = [...new Set(departmentRoles.map(({ department }) => department))];
  const departmentRooms = departments.map(department => ({ id: department, kind: "department" }) satisfies Room);
  const agents = agentNames.filter(name => name !== PM_OCCUPANT.id).map(name => placeAgent(name, departmentRoles));

  return {
    rooms: [...departmentRooms, FOUNDERS_ROOM, LOBBY_ROOM],
    occupants: [PM_OCCUPANT, FOUNDER_OCCUPANT, ...agents]
  } satisfies FloorPlan;
};

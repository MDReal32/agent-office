import type { FloorPlan, Person, Room } from "@example-org/office-api";

import { FOUNDERS_ROOM, LOBBY_ROOM, PM_OCCUPANT, ROOT_FOUNDER_OCCUPANT } from "../const";
import type { DepartmentRole } from "../types/department-role";
import type { People } from "../types/people";
import { bySeatingOrder } from "./by-seating-order";
import { placeAgent } from "./place-agent";
import { roomOfDepartment } from "./room-of-department";

/**
 * `assistant` is the person every Claude Code session outside the office is played as.
 */
export const buildFloorPlan = (
  agentNames: string[],
  departmentRoles: DepartmentRole[],
  people: People,
  assistant: Person | null = null
) => {
  const roomIds = [...new Set(departmentRoles.map(({ department }) => roomOfDepartment(department)))];
  const departmentRooms = roomIds.map(id => ({ id, kind: "department" }) satisfies Room);
  const agents = agentNames
    .filter(name => name !== PM_OCCUPANT.id)
    .map(name => placeAgent(name, departmentRoles, people[name] ?? null))
    .sort(bySeatingOrder);
  const pm = { ...PM_OCCUPANT, person: people[PM_OCCUPANT.id] ?? null };

  return {
    rooms: [...departmentRooms, FOUNDERS_ROOM, LOBBY_ROOM],
    occupants: [pm, ROOT_FOUNDER_OCCUPANT, ...agents],
    assistant,
    present: []
  } satisfies FloorPlan;
};

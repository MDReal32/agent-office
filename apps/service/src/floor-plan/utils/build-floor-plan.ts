import type { FloorPlan, Person, Room } from "@agent-office/api";

import { FOUNDERS_ROOM, LOBBY_ROOM, ROOT_FOUNDER_OCCUPANT } from "../const";
import type { DepartmentRole } from "../types/department-role";
import type { FloorPlanLayout } from "../types/floor-plan-layout";
import type { People } from "../types/people";
import { bySeatingOrder } from "./by-seating-order";
import { placeAgent } from "./place-agent";
import { roomOfDepartment } from "./room-of-department";

/**
 * The coordinator is always seated, at its role's desk, even though it may have no agent file.
 * `assistant` is the person every Claude Code session outside the office is played as.
 */
export const buildFloorPlan = (
  layout: FloorPlanLayout,
  agentNames: string[],
  departmentRoles: DepartmentRole[],
  people: People,
  assistant: Person | null = null
) => {
  const roomIds = [...new Set(departmentRoles.map(({ department }) => roomOfDepartment(layout, department)))];
  const departmentRooms = roomIds.map(id => ({ id, kind: "department" }) satisfies Room);
  const agents = agentNames
    .filter(name => name !== layout.coordinator)
    .map(name => placeAgent(layout, name, departmentRoles, people[name] ?? null))
    .sort(bySeatingOrder(layout));
  const coordinator = placeAgent(layout, layout.coordinator, departmentRoles, people[layout.coordinator] ?? null);

  return {
    rooms: [...departmentRooms, FOUNDERS_ROOM, LOBBY_ROOM],
    occupants: [coordinator, ROOT_FOUNDER_OCCUPANT, ...agents],
    coordinator: layout.coordinator,
    assistant,
    present: []
  } satisfies FloorPlan;
};

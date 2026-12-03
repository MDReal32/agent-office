import type { Occupant, Person } from "@agent-office/api";

import { LOBBY_ROOM } from "../const";
import type { DepartmentRole } from "../types/department-role";
import type { FloorPlanLayout } from "../types/floor-plan-layout";
import { agentNameOf } from "./agent-name-of";
import { roomOfDepartment } from "./room-of-department";

export const placeAgent = (
  layout: FloorPlanLayout,
  agentName: string,
  departmentRoles: DepartmentRole[],
  person: Person | null
) => {
  const departmentRole = departmentRoles.find(candidate => agentNameOf(candidate) === agentName);

  return {
    id: agentName,
    kind: "agent",
    roomId: departmentRole ? roomOfDepartment(layout, departmentRole.department) : LOBBY_ROOM.id,
    department: departmentRole?.department ?? null,
    person
  } satisfies Occupant;
};

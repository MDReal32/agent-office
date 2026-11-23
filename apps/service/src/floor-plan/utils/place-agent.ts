import { LOBBY_ROOM } from "../const";
import type { DepartmentRole } from "../types/department-role";
import type { Occupant } from "../types/occupant";
import { agentNameOf } from "./agent-name-of";

export const placeAgent = (agentName: string, departmentRoles: DepartmentRole[]) => {
  const departmentRole = departmentRoles.find(candidate => agentNameOf(candidate) === agentName);

  return {
    id: agentName,
    kind: "agent",
    roomId: departmentRole?.department ?? LOBBY_ROOM.id
  } satisfies Occupant;
};

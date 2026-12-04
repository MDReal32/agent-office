import type { Occupant } from "@agent-office/api";

import { LOBBY_ROOM } from "../const";
import type { FloorPlanLayout } from "../types/floor-plan-layout";
import type { WorkspaceAgent } from "../types/workspace-agent";
import { roomOfDepartment } from "./room-of-department";

export const placeAgent = (layout: FloorPlanLayout, { id, department, person }: WorkspaceAgent) => {
  const roomId = department === null ? null : roomOfDepartment(layout, department);

  return {
    id,
    kind: "agent",
    roomId: roomId ?? LOBBY_ROOM.id,
    department,
    person
  } satisfies Occupant;
};

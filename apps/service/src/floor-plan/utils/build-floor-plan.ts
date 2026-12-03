import type { FloorPlan, Person, Room } from "@agent-office/api";

import { FOUNDERS_ROOM, LOBBY_ROOM } from "../const";
import type { FloorPlanLayout } from "../types/floor-plan-layout";
import type { WorkspaceAgent } from "../types/workspace-agent";
import { bySeatingOrder } from "./by-seating-order";
import { placeAgent } from "./place-agent";

/**
 * Every room of the workspace is drawn, also one that holds nobody yet. The coordinator is always
 * seated, though it may have no agent file; one that has the coordinator's name is left out, since the
 * coordinator is described by the workspace's `office.yml`. `assistant` is the person every Claude
 * Code session outside the office is played as.
 */
export const buildFloorPlan = (
  layout: FloorPlanLayout,
  coordinator: WorkspaceAgent,
  agents: WorkspaceAgent[],
  assistant: Person | null = null
) => {
  const departmentRooms = Object.keys(layout.rooms).map(id => ({ id, kind: "department" }) satisfies Room);
  const seated = agents
    .filter(({ id }) => id !== coordinator.id)
    .map(agent => placeAgent(layout, agent))
    .sort(bySeatingOrder(layout));

  return {
    rooms: [...departmentRooms, FOUNDERS_ROOM, LOBBY_ROOM],
    occupants: [placeAgent(layout, coordinator), ...seated],
    coordinator: coordinator.id,
    assistant,
    present: []
  } satisfies FloorPlan;
};

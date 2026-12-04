import { join } from "node:path";

import type { Hire } from "../../hiring/types/hire";
import { loadOfficeConfig } from "../../workspace/utils/load-office-config";
import { buildFloorPlan } from "./build-floor-plan";
import { markWaitingHires } from "./mark-waiting-hires";
import { readPerson } from "./read-person";
import { readWorkspaceAgents } from "./read-workspace-agents";

/**
 * The floor plan as the workspace describes it on disk now, in its `office.yml` and its agent files, so
 * a change to either shows without restarting the office. An agent whose pull request is still open is
 * seated too, in the room the pull request gives it, until its file is in the workspace.
 */
export const loadFloorPlan = (workspaceRoot: string, hires: Hire[] = []) => {
  const { rooms, coordinator, assistant, agents } = loadOfficeConfig(workspaceRoot);
  const workspaceAgents = readWorkspaceAgents(join(workspaceRoot, agents));
  const waiting = hires.filter(({ agent }) => !workspaceAgents.some(({ id }) => id === agent.id));
  const hireRooms = Object.fromEntries(waiting.flatMap(({ room }) => (room ? [[room.id, room.departments]] : [])));
  const hireAgents = waiting.map(({ agent }) => ({ id: agent.id, department: agent.department, person: agent.person }));

  const plan = buildFloorPlan(
    { rooms: { ...rooms, ...hireRooms } },
    {
      id: coordinator.agent,
      department: coordinator.department ?? null,
      person: coordinator.person ? readPerson(join(workspaceRoot, coordinator.person)) : null
    },
    [...workspaceAgents, ...hireAgents],
    assistant.person ? readPerson(join(workspaceRoot, assistant.person)) : null
  );

  return markWaitingHires(plan, waiting);
};

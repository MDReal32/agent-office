import { join } from "node:path";

import { loadOfficeConfig } from "../../workspace/utils/load-office-config";
import { buildFloorPlan } from "./build-floor-plan";
import { readPerson } from "./read-person";
import { readWorkspaceAgents } from "./read-workspace-agents";

/**
 * The floor plan as the workspace describes it on disk now, in its `office.yml` and its agent files, so
 * a change to either shows without restarting the office.
 */
export const loadFloorPlan = (workspaceRoot: string) => {
  const { rooms, coordinator, assistant, agents } = loadOfficeConfig(workspaceRoot);

  return buildFloorPlan(
    { rooms },
    {
      id: coordinator.agent,
      department: coordinator.department ?? null,
      person: coordinator.person ? readPerson(join(workspaceRoot, coordinator.person)) : null
    },
    readWorkspaceAgents(join(workspaceRoot, agents)),
    assistant.person ? readPerson(join(workspaceRoot, assistant.person)) : null
  );
};

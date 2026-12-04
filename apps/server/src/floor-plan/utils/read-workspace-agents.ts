import { existsSync, readdirSync } from "node:fs";
import { join } from "node:path";

import { AGENT_FILE_EXTENSION } from "../const";
import { readWorkspaceAgent } from "./read-workspace-agent";

/**
 * The agents defined in the workspace's agents folder, in the order of their file names, or none when
 * the folder isn't there.
 */
export const readWorkspaceAgents = (agentsDirectory: string) => {
  if (!existsSync(agentsDirectory)) {
    return [];
  }

  return readdirSync(agentsDirectory, { withFileTypes: true })
    .filter(entry => entry.isFile() && entry.name.endsWith(AGENT_FILE_EXTENSION))
    .map(entry => entry.name)
    .sort()
    .map(fileName => readWorkspaceAgent(join(agentsDirectory, fileName)));
};

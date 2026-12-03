import { constants, copyFileSync, existsSync, mkdirSync, readdirSync } from "node:fs";
import { join } from "node:path";

import { AGENT_FILE_EXTENSION } from "../../floor-plan/const";
import { STARTING_AGENTS_PATH } from "../const";
import type { StartingAgentOutcome } from "../types/starting-agent-outcome";

/**
 * Copies the office's starting agents into the workspace's agents folder, leaving a file of the same
 * name that is already there as it is: from then on it is the workspace's own.
 */
export const writeStartingAgents = (officeRoot: string, agentsDirectory: string): StartingAgentOutcome[] => {
  const startingAgentsDirectory = join(officeRoot, STARTING_AGENTS_PATH);
  mkdirSync(agentsDirectory, { recursive: true });

  return readdirSync(startingAgentsDirectory)
    .filter(fileName => fileName.endsWith(AGENT_FILE_EXTENSION))
    .map(fileName => {
      const target = join(agentsDirectory, fileName);
      if (existsSync(target)) {
        return { fileName, written: false };
      }

      copyFileSync(join(startingAgentsDirectory, fileName), target, constants.COPYFILE_EXCL);
      return { fileName, written: true };
    });
};

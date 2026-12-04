import { readFileSync } from "node:fs";
import { join } from "node:path";

import type { OfficeConfig } from "../../workspace/types/office-config";
import { COORDINATOR_INSTRUCTIONS } from "../const";
import type { SessionRole } from "../types/session-role";

/**
 * The coordinator runs as Claude Code's own main thread, told the office's instructions and then the
 * workspace's own, from the file `office.yml` names.
 */
export const buildCoordinatorRole = (
  workspaceRoot: string,
  { model, instructions }: OfficeConfig["coordinator"]
): SessionRole => {
  const workspaceInstructions = instructions ? readFileSync(join(workspaceRoot, instructions), "utf8").trim() : "";

  return {
    model,
    instructions: [COORDINATOR_INSTRUCTIONS, workspaceInstructions].filter(text => text !== "").join("\n\n")
  };
};

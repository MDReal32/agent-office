import { OFFICE_CONFIG_FILE } from "../../workspace/const";
import type { HirePromptContext } from "../types/hire-prompt-context";

export const buildHirePrompt = ({ change, baseBranch }: HirePromptContext) =>
  [
    `The pull request goes into ${baseBranch}.`,
    `It adds the agent file ${change.agentPath}:\n<agent-file>\n${change.agentFile}</agent-file>`,
    change.room
      ? `It also sets the ${change.room.id} room's departments in ${OFFICE_CONFIG_FILE} to: ${change.room.departments.join(", ")}.`
      : null
  ]
    .filter(part => part !== null)
    .join("\n\n");

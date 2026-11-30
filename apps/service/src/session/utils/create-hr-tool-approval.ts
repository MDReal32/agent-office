import type { CanUseTool } from "@anthropic-ai/claude-agent-sdk";

import type { OfficeEventBus } from "../../events/office-event-bus.service";
import type { TaskRegistry } from "../../events/task-registry";
import { HR_FILE_TOOLS } from "../const";
import { createToolDenial } from "./create-tool-denial";
import { isHrCommandAllowed } from "./is-hr-command-allowed";
import { isHrFileAllowed } from "./is-hr-file-allowed";

/**
 * Lets HR change the files it owns and run git, `gh` and the docs check, and denies every other tool call that
 * needs a person's OK exactly as `createToolDenial` does.
 */
export const createHrToolApproval = (
  events: OfficeEventBus,
  tasks: TaskRegistry,
  leadId: string,
  workspaceRoot: string
): CanUseTool => {
  const deny = createToolDenial(events, tasks, leadId);

  return async (toolName, input, options) => {
    const filePath = input.file_path;
    const command = input.command;
    const allowed =
      (HR_FILE_TOOLS.has(toolName) && typeof filePath === "string" && isHrFileAllowed(workspaceRoot, filePath)) ||
      (toolName === "Bash" && typeof command === "string" && isHrCommandAllowed(command));
    if (!allowed) {
      return deny(toolName, input, options);
    }

    return { behavior: "allow", updatedInput: input };
  };
};

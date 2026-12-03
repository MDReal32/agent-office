import type { CanUseTool } from "@anthropic-ai/claude-agent-sdk";

import type { OfficeEventBus } from "../../events/office-event-bus.service";
import type { TaskRegistry } from "../../events/task-registry";
import type { WriterConfig } from "../../workspace/types/writer-config";
import { WRITER_FILE_TOOLS } from "../const";
import { createToolDenial } from "./create-tool-denial";
import { isWriterCommandAllowed } from "./is-writer-command-allowed";
import { isWriterFileAllowed } from "./is-writer-file-allowed";

/**
 * Lets a writer change the files inside its paths and run its programs and commands, and denies every
 * other tool call that needs a person's OK exactly as `createToolDenial` does.
 */
export const createWriterToolApproval = (
  events: OfficeEventBus,
  tasks: TaskRegistry,
  leadId: string,
  workspaceRoot: string,
  writer: WriterConfig
): CanUseTool => {
  const deny = createToolDenial(events, tasks, leadId);

  return async (toolName, input, options) => {
    const filePath = input.file_path;
    const command = input.command;
    const allowed =
      (WRITER_FILE_TOOLS.has(toolName) &&
        typeof filePath === "string" &&
        isWriterFileAllowed(workspaceRoot, writer.paths, filePath)) ||
      (toolName === "Bash" && typeof command === "string" && isWriterCommandAllowed(writer, command));
    if (!allowed) {
      return deny(toolName, input, options);
    }

    return { behavior: "allow", updatedInput: input };
  };
};

import type { WorkFinishedEvent } from "@example-org/office-api";

import type { DeskStatus } from "./types/desk-status";

export const FINISHED_DESK_STATUS: Record<WorkFinishedEvent["status"], DeskStatus> = {
  completed: "done",
  failed: "failed",
  stopped: "failed"
};

/**
 * The opening every department agent puts on its messages, such as `🤖 PM coordinator:`, with the line
 * break that may follow it.
 */
export const ROLE_SIGNATURE = /^\s*🤖[^:\n]*:[ \t]*\n?/u;

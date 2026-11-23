import type { WorkFinishedEvent } from "@example-org/office-api";

import type { DeskStatus } from "./types/desk-status";

export const FINISHED_DESK_STATUS: Record<WorkFinishedEvent["status"], DeskStatus> = {
  completed: "done",
  failed: "failed",
  stopped: "failed"
};

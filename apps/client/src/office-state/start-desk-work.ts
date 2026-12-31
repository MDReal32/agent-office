import { OFFICE_WORK_PREFIX } from "@agent-office/api";

import type { DeskState } from "./types/desk-state";

export const startDeskWork = (desk: DeskState, taskId: string, assignment: string): DeskState => ({
  ...desk,
  ...(taskId.startsWith(OFFICE_WORK_PREFIX)
    ? { officeWork: new Map(desk.officeWork).set(taskId, assignment) }
    : { isAtSomethingElse: true }),
  status: "working",
  assignment,
  tool: null,
  toolDetail: null,
  browserPage: null,
  progress: null,
  summary: null,
  usage: null,
  refusedTool: null
});

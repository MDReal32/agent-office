import type { OFFICE_EVENT } from "../const";
import type { WorkUsage } from "./work-usage";

/**
 * `sessionId` is the Claude Code session outside the office the work was done in, such as a
 * terminal or desktop session in the same workspace, and null for work in the office's own session,
 * whose reports belong in its chat.
 */
export interface WorkFinishedEvent {
  type: typeof OFFICE_EVENT.workFinished;
  actorId: string;
  taskId: string;
  status: "completed" | "failed" | "stopped";
  summary: string;
  usage: WorkUsage | null;
  sessionId: string | null;
}

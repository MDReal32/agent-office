import type { OFFICE_EVENT } from "../const";
import type { WorkUsage } from "./work-usage";

export interface WorkFinishedEvent {
  type: typeof OFFICE_EVENT.workFinished;
  actorId: string;
  taskId: string;
  status: "completed" | "failed" | "stopped";
  summary: string;
  usage: WorkUsage | null;
}

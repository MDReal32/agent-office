import type { OFFICE_EVENT } from "../const";
import type { WorkUsage } from "./work-usage";

export interface WorkProgressedEvent {
  type: typeof OFFICE_EVENT.workProgressed;
  actorId: string;
  taskId: string;
  summary: string | null;
  tool: string | null;
  usage: WorkUsage;
}

import type { OFFICE_EVENT } from "../const";

export interface WorkToolEvent {
  type: typeof OFFICE_EVENT.workTool;
  actorId: string;
  tool: string;
}

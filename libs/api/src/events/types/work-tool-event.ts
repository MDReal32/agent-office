import type { OFFICE_EVENT } from "../const";

/** `detail` is what the tool is called with, for people to read, left out when nothing is known of it. */
export interface WorkToolEvent {
  type: typeof OFFICE_EVENT.workTool;
  actorId: string;
  tool: string;
  detail?: string;
}

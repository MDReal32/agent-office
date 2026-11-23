import type { OFFICE_EVENT } from "../const";

export interface WorkStartedEvent {
  type: typeof OFFICE_EVENT.workStarted;
  actorId: string;
  taskId: string;
  assignment: string;
}

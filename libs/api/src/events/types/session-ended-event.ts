import type { OFFICE_EVENT } from "../const";

export interface SessionEndedEvent {
  type: typeof OFFICE_EVENT.sessionEnded;
  reason: "closed" | "failed";
}

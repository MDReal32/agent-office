import type { OFFICE_EVENT } from "../const";

/**
 * PM's session stopped in the middle of its work. The next message to PM starts it again.
 */
export interface SessionEndedEvent {
  type: typeof OFFICE_EVENT.sessionEnded;
  actorId: string;
}

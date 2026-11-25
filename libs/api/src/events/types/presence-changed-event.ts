import type { OFFICE_EVENT } from "../const";

/**
 * A founder opened the office page and sits at their desk, or closed it and left the desk empty.
 */
export interface PresenceChangedEvent {
  type: typeof OFFICE_EVENT.presenceChanged;
  actorId: string;
  present: boolean;
}

import type { OFFICE_EVENT } from "../const";

/**
 * The repository the owner is asked to let go came further or is settled, so a page that shows it reads it
 * again.
 */
export interface DisconnectionChangedEvent {
  type: typeof OFFICE_EVENT.disconnectionChanged;
}

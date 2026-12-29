import type { OFFICE_EVENT } from "../const";

/**
 * The repository the owner is asked about came further or is settled, so a page that shows it reads it
 * again.
 */
export interface ConnectionChangedEvent {
  type: typeof OFFICE_EVENT.connectionChanged;
}

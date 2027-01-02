import type { OFFICE_EVENT } from "../const";

/**
 * The company brief or the study for it stands differently now, so a page that shows them reads them
 * again.
 */
export interface BriefChangedEvent {
  type: typeof OFFICE_EVENT.briefChanged;
}

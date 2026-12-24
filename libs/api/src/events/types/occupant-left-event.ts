import type { OFFICE_EVENT } from "../const";

/**
 * Someone's desk is gone from the floor plan, as a session's outside the office is once it ended.
 */
export interface OccupantLeftEvent {
  type: typeof OFFICE_EVENT.occupantLeft;
  actorId: string;
}

import type { Occupant } from "./occupant";
import type { Person } from "./person";
import type { Room } from "./room";

/**
 * `assistant` is the person every Claude Code session outside the office is played as, also for a
 * session whose desk is not on the floor plan, such as one from before the service restarted.
 */
export interface FloorPlan {
  rooms: Room[];
  occupants: Occupant[];
  assistant: Person | null;
}

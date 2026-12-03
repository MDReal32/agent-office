import type { Occupant } from "./occupant";
import type { Person } from "./person";
import type { Room } from "./room";

/**
 * `coordinator` is the id of the agent the chat talks to when it addresses no one.
 * `assistant` is the person every Claude Code session outside the office is played as, also for a
 * session whose desk is not on the floor plan, such as one from before the service restarted.
 * `present` holds the desk ids of the founders who have the office page open now; every other founder's
 * desk stands empty.
 */
export interface FloorPlan {
  rooms: Room[];
  occupants: Occupant[];
  coordinator: string;
  assistant: Person | null;
  present: string[];
}

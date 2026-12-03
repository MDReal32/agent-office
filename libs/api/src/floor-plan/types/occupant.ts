import type { Person } from "./person";

/**
 * `department` is the department an agent's file names, null for a person and for an agent that
 * belongs to none. It differs from `roomId`, since a room holds departments. `person` is the person an
 * agent is played as, from its agent file, null for anyone without one.
 */
export interface Occupant {
  id: string;
  kind: "agent" | "person";
  roomId: string;
  department: string | null;
  person: Person | null;
}

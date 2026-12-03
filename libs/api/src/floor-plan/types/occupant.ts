import type { Person } from "./person";

/**
 * `department` is the department an agent's role belongs to, null for a person and for an agent that
 * belongs to none. It can differ from `roomId`, since some departments share a room. `person` is the
 * person a department role is played as, from its agent file, null for anyone without one.
 */
export interface Occupant {
  id: string;
  kind: "agent" | "person";
  roomId: string;
  department: string | null;
  person: Person | null;
}

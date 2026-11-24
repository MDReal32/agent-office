/**
 * `department` is the department an agent's role belongs to, null for a person and for an agent that
 * belongs to none. It can differ from `roomId`, since some departments share a room.
 */
export interface Occupant {
  id: string;
  kind: "agent" | "person";
  roomId: string;
  department: string | null;
}

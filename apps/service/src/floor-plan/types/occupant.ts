export interface Occupant {
  id: string;
  kind: "agent" | "person";
  roomId: string;
}

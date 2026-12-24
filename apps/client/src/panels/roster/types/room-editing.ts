import type { RosterRoom } from "@agent-office/api";

export interface RoomEditing {
  kind: "room";
  room: RosterRoom | null;
}

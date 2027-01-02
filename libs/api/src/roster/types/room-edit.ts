import type { RosterRoom } from "./roster-room";

/**
 * A room as its form saves it. `replaces` is the room as the form opened it: the office refuses the save
 * when the room has changed since.
 */
export interface RoomEdit {
  room: RosterRoom;
  replaces: RosterRoom;
}

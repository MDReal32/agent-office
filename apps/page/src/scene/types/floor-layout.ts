import type { FacilityLayout } from "./facility-layout";
import type { RoomLayout } from "./room-layout";

/**
 * The whole floor, centred on the origin: `width` and `depth` are the rooms' outer edges, `hallZ` is the
 * hall's centre line, and `entranceX` is where the front wall opens, into the middle of the reception.
 */
export interface FloorLayout {
  rooms: RoomLayout[];
  facilities: FacilityLayout[];
  width: number;
  depth: number;
  hallZ: number;
  entranceX: number;
}

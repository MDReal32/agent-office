import type { Room } from "@example-org/office-api";

import { DESK_CELL_DEPTH, DESK_CELL_WIDTH, DESKS_PER_ROW, ROOM_PADDING, ROOM_WIDTH } from "../const";
import type { RoomLayout } from "../types/room-layout";
import { measureRoomDepth } from "./measure-room-depth";

/**
 * Places a room by its left and back edges and fills it with desks row by row, left to right.
 */
export const placeRoom = (room: Room, occupantIds: string[], left: number, back: number) => {
  const depth = measureRoomDepth(occupantIds.length);
  const layout: RoomLayout = {
    room,
    x: left + ROOM_WIDTH / 2,
    z: back + depth / 2,
    width: ROOM_WIDTH,
    depth,
    desks: occupantIds.map((occupantId, index) => ({
      occupantId,
      x: left + ROOM_PADDING + ((index % DESKS_PER_ROW) + 0.5) * DESK_CELL_WIDTH,
      z: back + ROOM_PADDING + (Math.floor(index / DESKS_PER_ROW) + 0.5) * DESK_CELL_DEPTH
    }))
  };
  return layout;
};

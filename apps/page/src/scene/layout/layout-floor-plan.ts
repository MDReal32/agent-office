import type { Occupant, Room } from "@example-org/office-api";

import { ROOM_GAP, ROOM_WIDTH, ROOMS_PER_ROW } from "../const";
import { measureRoomDepth } from "./measure-room-depth";
import { placeRoom } from "./place-room";

/**
 * Lays the rooms out in rows of `ROOMS_PER_ROW`, in the floor plan's order, centred on the origin. A
 * row is as deep as its deepest room, and an occupant whose room the plan does not list gets no desk.
 */
export const layoutFloorPlan = (rooms: Room[], occupants: Occupant[]) => {
  const occupantIdsByRoom = rooms.map(room => occupants.filter(({ roomId }) => roomId === room.id).map(({ id }) => id));
  const rowStarts = rooms.map((_, index) => index).filter(index => index % ROOMS_PER_ROW === 0);
  const rowDepths = rowStarts.map(start =>
    Math.max(...occupantIdsByRoom.slice(start, start + ROOMS_PER_ROW).map(ids => measureRoomDepth(ids.length)))
  );
  const totalWidth = Math.min(rooms.length, ROOMS_PER_ROW) * (ROOM_WIDTH + ROOM_GAP) - ROOM_GAP;
  const totalDepth = rowDepths.reduce((sum, depth) => sum + depth + ROOM_GAP, -ROOM_GAP);

  return rooms.map((room, index) => {
    const row = Math.floor(index / ROOMS_PER_ROW);
    const column = index % ROOMS_PER_ROW;
    const back = -totalDepth / 2 + rowDepths.slice(0, row).reduce((sum, depth) => sum + depth + ROOM_GAP, 0);
    const left = -totalWidth / 2 + column * (ROOM_WIDTH + ROOM_GAP);
    return placeRoom(room, occupantIdsByRoom[index] ?? [], left, back);
  });
};

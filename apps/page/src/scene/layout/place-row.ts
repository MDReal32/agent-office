import { ROOM_GAP } from "../const";
import type { PlannedRoom } from "../types/planned-room";
import type { RowSide } from "../types/row-side";
import { placeRoom } from "./place-room";

/**
 * Sets a row of rooms side by side from `left`, `ROOM_GAP` apart, each with its door on `hallEdge`:
 * a back-row room stands behind that edge facing +z, a front-row room in front of it turned to face -z.
 */
export const placeRow = (row: PlannedRoom[], left: number, hallEdge: number, side: RowSide) =>
  row.map(({ room, plan, occupantIds }, index) => {
    const before = row.slice(0, index).reduce((sum, { plan: previous }) => sum + previous.width + ROOM_GAP, 0);
    const x = left + before + plan.width / 2;
    const z = side === "back" ? hallEdge - plan.depth / 2 : hallEdge + plan.depth / 2;
    return placeRoom(room, plan, occupantIds, { x, z }, side === "back" ? 0 : Math.PI);
  });

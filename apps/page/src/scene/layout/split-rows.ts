import type { PlannedRoom } from "../types/planned-room";
import { measureRow } from "./measure-row";

/**
 * Deals rooms between the back row and the front row in their order, each to whichever row is
 * narrower so far, so both rows come out about as wide.
 */
export const splitRows = (rooms: PlannedRoom[]) =>
  rooms.reduce(
    (rows, room) =>
      measureRow(rows.back) <= measureRow(rows.front)
        ? { back: [...rows.back, room], front: rows.front }
        : { back: rows.back, front: [...rows.front, room] },
    { back: [] as PlannedRoom[], front: [] as PlannedRoom[] }
  );

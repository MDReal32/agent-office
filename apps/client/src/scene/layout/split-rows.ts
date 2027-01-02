import { FACILITY_MIN_WIDTH } from "../const";
import type { FloorRows } from "../types/floor-rows";
import type { PlannedRoom } from "../types/planned-room";
import { measureFloorWidth } from "./measure-floor-width";
import { measureRow } from "./measure-row";

/**
 * Deals rooms in their order to whichever row leaves the floor narrower, so both rows come out about
 * as wide. A front-row room goes to the narrower side of the reception, which keeps the reception and
 * the entrance near the middle.
 */
export const splitRows = (rooms: PlannedRoom[]) => {
  const rows: FloorRows = { back: [], frontLeft: [], frontRight: [] };

  for (const room of rooms) {
    const frontHalf =
      FACILITY_MIN_WIDTH.kitchen + measureRow(rows.frontLeft) <=
      FACILITY_MIN_WIDTH.restrooms + measureRow(rows.frontRight)
        ? rows.frontLeft
        : rows.frontRight;
    const withBack = measureFloorWidth({ ...rows, back: [...rows.back, room] });
    const withFront = measureFloorWidth({ ...rows, frontLeft: [...rows.frontLeft, room] });

    (withBack <= withFront ? rows.back : frontHalf).push(room);
  }

  return rows;
};

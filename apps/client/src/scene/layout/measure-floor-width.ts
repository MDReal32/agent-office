import { FACILITY_MIN_WIDTH } from "../const";
import type { FloorRows } from "../types/floor-rows";
import { measureRow } from "./measure-row";

/**
 * How wide the floor must be for both rows to fit: the back row with its meeting room, or the front
 * row with the kitchen, the reception and the restrooms, whichever is wider.
 */
export const measureFloorWidth = ({ back, frontLeft, frontRight }: FloorRows) =>
  Math.max(
    FACILITY_MIN_WIDTH.meeting + measureRow(back),
    FACILITY_MIN_WIDTH.kitchen +
      FACILITY_MIN_WIDTH.reception +
      FACILITY_MIN_WIDTH.restrooms +
      measureRow(frontLeft) +
      measureRow(frontRight)
  );

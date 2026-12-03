import { POD_DEPTH, POD_WIDTH } from "../const";
import type { FloorSpot } from "../types/floor-spot";

/**
 * The centre of one pod-sized cell in a room `across` cells wide and `rows` deep, from the room's
 * centre, numbering cells row by row.
 */
export const cellCentre = (cell: number, across: number, rows: number) =>
  ({
    x: ((cell % across) - (across - 1) / 2) * POD_WIDTH,
    z: (Math.floor(cell / across) - (rows - 1) / 2) * POD_DEPTH
  }) satisfies FloorSpot;

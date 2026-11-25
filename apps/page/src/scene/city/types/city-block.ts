import type { BlockRole } from "./block-role";

/**
 * One block of the city grid: `column` and `row` count blocks from the office's (0, 0), with rows
 * growing towards the front, and `x` and `z` are its centre.
 */
export interface CityBlock {
  column: number;
  row: number;
  x: number;
  z: number;
  role: BlockRole;
}

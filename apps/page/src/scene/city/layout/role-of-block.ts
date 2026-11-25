import type { BlockRole } from "../types/block-role";

/**
 * The office's block is the site, the block straight across the street in front is its parking lot,
 * and the rest hold buildings: low in front, where the camera looks from, taller to the sides and
 * tallest behind.
 */
export const roleOfBlock = (column: number, row: number): BlockRole => {
  if (column === 0 && row === 0) {
    return "site";
  }

  if (column === 0 && row === 1) {
    return "parking";
  }

  if (row > 0) {
    return "low";
  }

  return row === 0 ? "mid" : "tall";
};

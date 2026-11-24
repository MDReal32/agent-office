import { TREE_SPACING } from "../const";

/**
 * Evenly spaced points from one end of a `length` to the other, about `TREE_SPACING` apart.
 */
export const spreadAlong = (length: number) => {
  const count = Math.max(1, Math.floor(length / TREE_SPACING));
  return Array.from({ length: count + 1 }, (_, index) => -length / 2 + (length / count) * index);
};

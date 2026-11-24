import type { RoomLayout } from "../types/room-layout";

/**
 * The width and depth of a floor that holds every room and is symmetric about the origin, so the
 * entrance in the middle of its front lines up with the gap the front row leaves for it.
 */
export const measureOffice = (layouts: RoomLayout[]) => {
  const reach = Math.max(...layouts.flatMap(({ x, width }) => [Math.abs(x - width / 2), Math.abs(x + width / 2)]));
  const back = Math.min(...layouts.map(({ z, depth }) => z - depth / 2));
  const front = Math.max(...layouts.map(({ z, depth }) => z + depth / 2));
  return { width: 2 * reach, depth: front - back };
};

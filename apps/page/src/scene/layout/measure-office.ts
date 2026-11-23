import type { RoomLayout } from "../types/room-layout";

/**
 * The width and depth of the floor the rooms cover. The layout is centred on the origin, so these
 * alone say where its edges are.
 */
export const measureOffice = (layouts: RoomLayout[]) => {
  const left = Math.min(...layouts.map(({ x, width }) => x - width / 2));
  const right = Math.max(...layouts.map(({ x, width }) => x + width / 2));
  const back = Math.min(...layouts.map(({ z, depth }) => z - depth / 2));
  const front = Math.max(...layouts.map(({ z, depth }) => z + depth / 2));
  return { width: right - left, depth: front - back };
};

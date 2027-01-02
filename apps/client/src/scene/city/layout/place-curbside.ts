import type { CurbsideSpot } from "../types/curbside-spot";
import { spreadAlong } from "./spread-along";

/**
 * Spots about `spacing` apart along all four sidewalks of a block `width` by `depth` centred on the
 * origin, `inset` in from its edge, turned to face the street. On the front, spots within `clearance`
 * of `entranceX` are left out, so the path to the entrance stays open.
 */
export const placeCurbside = (
  width: number,
  depth: number,
  inset: number,
  spacing: number,
  entranceX: number,
  clearance: number
) => {
  const halfWidth = width / 2 - inset;
  const halfDepth = depth / 2 - inset;
  const front = spreadAlong(2 * halfWidth, spacing).map((x, index) => ({ x, z: halfDepth, rotation: 0, index }));
  const back = spreadAlong(2 * halfWidth, spacing).map((x, index) => ({ x, z: -halfDepth, rotation: Math.PI, index }));
  const left = spreadAlong(2 * halfDepth, spacing).map((z, index) => ({
    x: -halfWidth,
    z,
    rotation: -Math.PI / 2,
    index
  }));
  const right = spreadAlong(2 * halfDepth, spacing).map((z, index) => ({
    x: halfWidth,
    z,
    rotation: Math.PI / 2,
    index
  }));

  return [
    ...front.filter(({ x }) => Math.abs(x - entranceX) > clearance),
    ...back,
    ...left,
    ...right
  ] satisfies CurbsideSpot[];
};

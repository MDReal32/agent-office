import type { FloorSpot } from "../types/floor-spot";

/**
 * Turns a point about the floor's origin by `angle` around the vertical axis, the way three.js turns
 * an object by `rotation.y`.
 */
export const rotateOnFloor = ({ x, z }: FloorSpot, angle: number) =>
  ({
    x: x * Math.cos(angle) + z * Math.sin(angle),
    z: -x * Math.sin(angle) + z * Math.cos(angle)
  }) satisfies FloorSpot;

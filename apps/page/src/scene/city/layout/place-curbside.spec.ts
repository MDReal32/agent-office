import { describe, expect, it } from "vitest";

import { placeCurbside } from "./place-curbside";

describe("placeCurbside", () => {
  const spots = placeCurbside(60, 30, 1, 6, 4, 3);

  it("lines all four sidewalks, inset from the edge", () => {
    expect(spots.some(({ z }) => z === 14)).toBe(true);
    expect(spots.some(({ z }) => z === -14)).toBe(true);
    expect(spots.some(({ x }) => x === -29)).toBe(true);
    expect(spots.some(({ x }) => x === 29)).toBe(true);
  });

  it("turns every spot to face its own street", () => {
    const facing = spots.map(({ x, z, rotation }) => ({ x, z, outX: Math.sin(rotation), outZ: Math.cos(rotation) }));

    expect(facing.every(({ x, z, outX, outZ }) => x * outX + z * outZ > 0)).toBe(true);
  });

  it("keeps the path to the entrance clear", () => {
    expect(spots.filter(({ z, x }) => z === 14 && Math.abs(x - 4) <= 3)).toEqual([]);
  });
});

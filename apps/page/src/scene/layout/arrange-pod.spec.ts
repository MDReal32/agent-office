import { describe, expect, it } from "vitest";

import { arrangePod } from "./arrange-pod";

describe("arrangePod", () => {
  it("seats four as two facing pairs, side by side", () => {
    const seats = arrangePod(4, { x: 0, z: 0 });

    expect(seats.filter(({ rotation }) => rotation === Math.PI)).toHaveLength(2);
    expect(seats.filter(({ rotation }) => rotation === 0)).toHaveLength(2);
    expect(seats[0]?.x).toBe(seats[1]?.x);
    expect(seats[2]?.x).toBe(seats[3]?.x);
    expect(seats[0]?.x).toBeLessThan(seats[2]?.x ?? 0);
  });

  it("keeps a pair of two on the pod's centre line, across from each other", () => {
    const seats = arrangePod(2, { x: 3, z: -1 });

    expect(seats.map(({ x }) => x)).toEqual([3, 3]);
    expect(seats.map(({ rotation }) => rotation)).toEqual([Math.PI, 0]);
    expect(seats[0]?.z).toBeLessThan(-1);
    expect(seats[1]?.z).toBeGreaterThan(-1);
  });
});

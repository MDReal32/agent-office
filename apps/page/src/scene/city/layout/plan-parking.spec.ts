import { describe, expect, it } from "vitest";

import { PARKING_BAY_WIDTH } from "../const";
import { planParking } from "./plan-parking";

const block = { column: 0, row: 1, x: 0, z: 45, role: "parking" } as const;

describe("planParking", () => {
  const bays = planParking(block, 60);

  it("lays two facing rows of bays across the aisle", () => {
    const rows = new Set(bays.map(({ z }) => z));

    expect(rows.size).toBe(2);
    expect(bays.filter(({ z }) => z < 45).every(({ rotation }) => rotation === 0)).toBe(true);
    expect(bays.filter(({ z }) => z > 45).every(({ rotation }) => rotation === Math.PI)).toBe(true);
  });

  it("spaces the bays a bay apart and parks a car in some of them", () => {
    const row = bays.filter(({ z }) => z < 45).map(({ x }) => x);

    expect((row[1] ?? Number.NaN) - (row[0] ?? Number.NaN)).toBeCloseTo(PARKING_BAY_WIDTH);
    expect(bays.some(({ car }) => car !== null)).toBe(true);
    expect(bays.some(({ car }) => car === null)).toBe(true);
  });
});

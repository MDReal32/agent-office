import { describe, expect, it } from "vitest";

import { LOT_SETBACK, STOREY_HEIGHT, TOWER_HEIGHT_RANGE } from "../const";
import { planTowers } from "./plan-towers";

const block = { column: 1, row: -1, x: 70, z: -40, role: "tall" } as const;

describe("planTowers", () => {
  const towers = planTowers(block, "tall", 60, 30);

  it("comes out the same every time", () => {
    expect(planTowers(block, "tall", 60, 30)).toEqual(towers);
  });

  it("keeps every building on its block, set back from the edges and apart", () => {
    const edges = [...towers].sort((first, second) => first.x - second.x);

    expect(edges.length).toBeGreaterThanOrEqual(2);
    expect(edges.every(({ x, width }) => x - width / 2 >= 70 - 30 + LOT_SETBACK - 1e-9)).toBe(true);
    expect(edges.every(({ x, width }) => x + width / 2 <= 70 + 30 - LOT_SETBACK + 1e-9)).toBe(true);
    expect(edges.every(({ depth }) => depth <= 30 - 2 * LOT_SETBACK)).toBe(true);
    expect(
      edges
        .slice(1)
        .every(({ x, width }, index) => x - width / 2 > (edges[index]?.x ?? 0) + (edges[index]?.width ?? 0) / 2)
    ).toBe(true);
  });

  it("builds whole storeys, near the height its block allows", () => {
    const [lowest, highest] = TOWER_HEIGHT_RANGE.tall;

    expect(towers.every(({ height }) => Number.isInteger(Math.round((height / STOREY_HEIGHT) * 1e6) / 1e6))).toBe(true);
    expect(towers.every(({ height }) => height >= lowest - STOREY_HEIGHT && height <= highest + STOREY_HEIGHT)).toBe(
      true
    );
  });
});

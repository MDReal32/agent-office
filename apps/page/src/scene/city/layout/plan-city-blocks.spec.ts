import { describe, expect, it } from "vitest";

import { BLOCKS_OUT, STREET_WIDTH } from "../const";
import { planCityBlocks } from "./plan-city-blocks";

describe("planCityBlocks", () => {
  const blocks = planCityBlocks(60, 30);

  it("puts the office's block in the middle of the grid", () => {
    expect(blocks.filter(({ role }) => role === "site").map(({ x, z }) => [x, z])).toEqual([[0, 0]]);
    expect(blocks).toHaveLength((2 * BLOCKS_OUT + 1) ** 2);
  });

  it("parts the blocks by a street", () => {
    const neighbour = blocks.find(({ column, row }) => column === 1 && row === 0);

    expect(neighbour?.x).toBe(60 + STREET_WIDTH);
  });

  it("puts the parking lot across the street in front and keeps the front low", () => {
    expect(blocks.find(({ role }) => role === "parking")).toMatchObject({ column: 0, row: 1 });
    expect(blocks.filter(({ row, role }) => row > 0 && role !== "parking").every(({ role }) => role === "low")).toBe(
      true
    );
    expect(blocks.filter(({ row }) => row < 0).every(({ role }) => role === "tall")).toBe(true);
  });
});

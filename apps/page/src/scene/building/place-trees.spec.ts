import { describe, expect, it } from "vitest";

import { placeTrees } from "./place-trees";

describe("placeTrees", () => {
  const trees = placeTrees(60, 40);

  it("plants each spot once, corners included", () => {
    const keys = trees.map(position => position.join(":"));

    expect(new Set(keys).size).toBe(keys.length);
  });

  it("keeps the front of the plaza, the camera's side, clear between its corners", () => {
    expect(trees.filter(([, , z]) => z === 20).map(([x]) => x)).toEqual([-30, 30]);
  });

  it("lines the back and both sides", () => {
    expect(trees.some(([x, , z]) => z === -20 && x === 0)).toBe(true);
    expect(trees.some(([x]) => x === -30)).toBe(true);
    expect(trees.some(([x]) => x === 30)).toBe(true);
  });
});

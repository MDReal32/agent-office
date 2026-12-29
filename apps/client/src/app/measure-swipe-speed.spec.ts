import { describe, expect, it } from "vitest";

import { measureSwipeSpeed } from "./measure-swipe-speed";

const at = (x: number, time: number) => ({ x, y: 0, time });

describe("measureSwipeSpeed", () => {
  it("counts the last moves only", () => {
    expect(measureSwipeSpeed([at(0, 0), at(200, 400), at(190, 450), at(150, 500)], 510)).toBe(-0.8);
  });

  it("follows a finger that turned back at the end", () => {
    expect(measureSwipeSpeed([at(0, 0), at(-200, 60), at(-150, 80), at(-90, 100), at(-40, 120)], 125)).toBeGreaterThan(
      1
    );
  });

  it("still knows a flick from two moves far apart", () => {
    expect(measureSwipeSpeed([at(0, 0), at(-80, 160)], 170)).toBe(-0.5);
  });

  it("is zero for a finger that stopped first", () => {
    expect(measureSwipeSpeed([at(0, 0), at(80, 100)], 300)).toBe(0);
  });
});

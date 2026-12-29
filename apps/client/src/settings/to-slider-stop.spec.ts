import { describe, expect, it } from "vitest";

import { toSliderStop } from "./to-slider-stop";

describe("toSliderStop", () => {
  it("keeps a stop within the slider's range", () => {
    expect([60, 75, 90, 100].map(toSliderStop)).toEqual([75, 75, 90, 100]);
  });
});

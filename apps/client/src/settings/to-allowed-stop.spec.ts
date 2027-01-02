import { describe, expect, it } from "vitest";

import { toAllowedStop } from "./to-allowed-stop";

describe("toAllowedStop", () => {
  it("keeps a stop within what may be chosen", () => {
    expect([0, 75, 90, 100].map(toAllowedStop)).toEqual([75, 75, 90, 100]);
  });
});

import { describe, expect, it } from "vitest";

import { toLimitLevel } from "./to-limit-level";

describe("toLimitLevel", () => {
  it("warns from 75 percent and calls 90 percent and over a danger", () => {
    expect([0, 74, 75, 89, 90, 100].map(toLimitLevel)).toEqual(["ok", "ok", "warning", "warning", "danger", "danger"]);
  });
});

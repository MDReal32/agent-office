import { describe, expect, it } from "vitest";

import { describeFullHours } from "./describe-full-hours";

describe("describeFullHours", () => {
  const hours = { enabled: true, from: "00:00", to: "09:00", areOn: false, timeZone: "Asia/Baku" };

  it("says when the whole limit may be used, and when that is now", () => {
    expect(describeFullHours(hours)).toMatch(/^Every day from 00:00 to 09:00 \(Asia\/Baku\).*100%.*above\.$/);
    expect(describeFullHours({ ...hours, areOn: true })).toMatch(/That counts now\.$/);
  });

  it("says that it is off", () => {
    expect(describeFullHours({ ...hours, enabled: false })).toMatch(/^Off\./);
  });
});

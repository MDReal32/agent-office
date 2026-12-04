import { describe, expect, it } from "vitest";

import { formatResetTime } from "./format-reset-time";

describe("formatResetTime", () => {
  const now = new Date(2026, 10, 24, 14, 5);

  it("gives the time alone for a reset later today", () => {
    expect(formatResetTime(new Date(2026, 10, 24, 18, 20).toISOString(), now)).toMatch(/^18.20$/);
  });

  it("puts the weekday in front of a reset on a later day", () => {
    const reset = new Date(2026, 10, 30, 9, 0);
    const weekday = reset.toLocaleDateString(undefined, { weekday: "short" });

    expect(formatResetTime(reset.toISOString(), now)).toMatch(new RegExp(`^${weekday} 09.00$`));
  });
});

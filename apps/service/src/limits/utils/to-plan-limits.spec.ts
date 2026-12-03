import { describe, expect, it } from "vitest";

import { toPlanLimits } from "./to-plan-limits";

describe("toPlanLimits", () => {
  it("keeps the 5-hour and weekly windows with when they start again", () => {
    expect(
      toPlanLimits({
        rate_limits_available: true,
        rate_limits: {
          five_hour: { utilization: 34, resets_at: "2026-11-24T18:20:00Z" },
          seven_day: { utilization: null, resets_at: null },
          seven_day_opus: { utilization: 80, resets_at: null }
        }
      })
    ).toEqual({ available: true, fiveHour: { utilization: 34, resetsAt: "2026-11-24T18:20:00Z" }, weekly: null });
  });

  it("is unavailable when plan limits don't apply, such as for an API key", () => {
    expect(toPlanLimits({ rate_limits_available: false, rate_limits: null })).toEqual({
      available: false,
      fiveHour: null,
      weekly: null
    });
  });
});

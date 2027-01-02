import { describe, expect, it } from "vitest";

import { formatResetTime } from "./format-reset-time";

describe("formatResetTime", () => {
  const now = new Date(2026, 10, 24, 14, 5);
  const today = new Date(2026, 10, 24, 18, 20).toISOString();
  const later = new Date(2026, 10, 30, 9, 0).toISOString();

  it("gives the time alone for a reset later today", () => {
    expect(formatResetTime(today, now, "de")).toBe("18:20");
  });

  it("adds the weekday to a reset on a later day", () => {
    expect(formatResetTime(later, now, "de")).toMatch(/^Mo\.?,? 09:00$/);
  });

  it("writes the time as the visitor's language does", () => {
    expect(formatResetTime(today, now, "en-US")).toMatch(/^06:20\sPM$/);
    expect(formatResetTime(later, now, "ru")).toMatch(/^пн,? 09:00$/);
  });
});

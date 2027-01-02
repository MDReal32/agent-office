import { describe, expect, it } from "vitest";

import { formatUsage } from "../panels/desk/format-usage";
import { formatCost } from "./format-cost";
import { formatPercent } from "./format-percent";

describe("the device's formats", () => {
  it("writes a share as each language does", () => {
    expect(formatPercent(42, "en")).toBe("42%");
    expect(formatPercent(42, "ru")).toMatch(/^42\s%$/);
    expect(formatPercent(42, "tr")).toBe("%42");
  });

  it("writes a cost in dollars", () => {
    expect(formatCost(1234.5, "en-US")).toBe("$1,234.50");
    expect(formatCost(1.5, "de")).toMatch(/^1,50\s\$$/);
  });

  it("writes the numbers of a run", () => {
    const usage = { totalTokens: 12345, toolUses: 7, durationMs: 1234 };

    expect(formatUsage(usage, "en")).toBe("12,345 tokens, 7 tool uses, 1.2 s");
    expect(formatUsage(usage, "de")).toBe("12.345 tokens, 7 tool uses, 1,2 s");
  });
});

import type { PlanItem } from "@example-org/office-api";
import { describe, expect, it } from "vitest";

import { applyPlanChange } from "./apply-plan-change";

const plan: PlanItem[] = [
  { content: "Read the code", status: "completed" },
  { content: "Make the change", status: "in_progress" },
  { content: "Run the checks", status: "pending" }
];

describe("applyPlanChange", () => {
  it("replaces the list with new steps", () => {
    expect(applyPlanChange(plan, { items: [{ content: "Start over", status: "pending" }] })).toEqual([
      { content: "Start over", status: "pending" }
    ]);
  });

  it("advances from the step in progress to the next pending one", () => {
    expect(applyPlanChange(plan, { advance: true }).map(({ status }) => status)).toEqual([
      "completed",
      "completed",
      "in_progress"
    ]);
  });

  it("completes and starts steps by position, counting from one", () => {
    expect(applyPlanChange(plan, { done: [2], start: 3 }).map(({ status }) => status)).toEqual([
      "completed",
      "completed",
      "in_progress"
    ]);
  });
});

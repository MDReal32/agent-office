import { describe, expect, it } from "vitest";

import { describeWaiting } from "./describe-waiting";

describe("describeWaiting", () => {
  it("counts the agents that still save their work", () => {
    expect(describeWaiting(3)).toBe("Waiting for 3 agents to save their work.");
  });

  it("speaks of one agent as one", () => {
    expect(describeWaiting(1)).toBe("Waiting for 1 agent to save its work.");
  });

  it("doesn't wait for no agents", () => {
    expect(describeWaiting(0)).toBe("None of its agents is at work any more.");
  });
});

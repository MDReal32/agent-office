import { describe, expect, it } from "vitest";

import { agentNameOf } from "./agent-name-of";

describe("agentNameOf", () => {
  it("joins the department and the role of a base role", () => {
    expect(agentNameOf({ department: "ba", role: "assistant", target: null })).toBe("ba-assistant");
  });

  it("adds a target version's target after a double hyphen", () => {
    expect(agentNameOf({ department: "ba", role: "assistant", target: "store" })).toBe("ba-assistant--store");
  });
});

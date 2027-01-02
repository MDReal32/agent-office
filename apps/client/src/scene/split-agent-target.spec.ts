import { describe, expect, it } from "vitest";

import { splitAgentTarget } from "./split-agent-target";

describe("splitAgentTarget", () => {
  it("leaves the id of a base role whole", () => {
    expect(splitAgentTarget("ba-assistant")).toEqual({ base: "ba-assistant", target: null });
  });

  it("splits a target version's id at the double hyphen", () => {
    expect(splitAgentTarget("ba-assistant--admin-panel")).toEqual({ base: "ba-assistant", target: "admin-panel" });
  });
});

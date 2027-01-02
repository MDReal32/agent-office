import { describe, expect, it } from "vitest";

import { isSystemAgent } from "./is-system-agent";

describe("isSystemAgent", () => {
  it("names HR and the coordinator, whatever the workspace calls it", () => {
    const isSystem = (agentId: string) => isSystemAgent(agentId, "pm");

    expect(["hr", "pm", "coordinator", "developer"].filter(isSystem)).toEqual(["hr", "pm"]);
  });
});

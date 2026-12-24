import { AGENT_MODELS } from "@agent-office/api";
import { describe, expect, it } from "vitest";

import { listModelChoices } from "./list-model-choices";

describe("listModelChoices", () => {
  it("offers a model of the agent's own beside the aliases", () => {
    expect(listModelChoices("claude-example-1")).toEqual(["claude-example-1", ...AGENT_MODELS]);
  });

  it("offers each alias once", () => {
    expect(listModelChoices(AGENT_MODELS[0])).toEqual([...AGENT_MODELS]);
    expect(listModelChoices(null)).toEqual([...AGENT_MODELS]);
  });
});

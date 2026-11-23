import { describe, expect, it } from "vitest";

import { mapResultMessage } from "./map-result-message";

describe("mapResultMessage", () => {
  it("finishes PM's turn with the session's running cost", () => {
    expect(mapResultMessage({ total_cost_usd: 0.42, is_error: false })).toEqual([
      { type: "turn.finished", actorId: "pm-coordinator", costUsd: 0.42, isError: false }
    ]);
  });

  it("marks a turn that failed, such as one without a Claude login", () => {
    expect(mapResultMessage({ total_cost_usd: 0, is_error: true })).toEqual([
      { type: "turn.finished", actorId: "pm-coordinator", costUsd: 0, isError: true }
    ]);
  });
});

import { describe, expect, it } from "vitest";

import type { SessionLead } from "../types/session-lead";
import { mapResultMessage } from "./map-result-message";

const PM_LEAD: SessionLead = { actorId: "pm-coordinator", conversationId: null };

const result = { total_cost_usd: 0.42, is_error: false, session_id: "agent-session-1" };

describe("mapResultMessage", () => {
  it("finishes PM's turn with the session's running cost", () => {
    expect(mapResultMessage(result, PM_LEAD)).toEqual([
      { type: "turn.finished", actorId: "pm-coordinator", costUsd: 0.42, isError: false }
    ]);
  });

  it("marks a turn that failed, such as one without a Claude login", () => {
    expect(mapResultMessage({ ...result, total_cost_usd: 0, is_error: true }, PM_LEAD)).toEqual([
      { type: "turn.finished", actorId: "pm-coordinator", costUsd: 0, isError: true }
    ]);
  });

  it("finishes an agent's own session at its desk, kept out of PM's chat", () => {
    const lead = { actorId: "devops-engineer", conversationId: "devops-engineer" };

    expect(mapResultMessage({ ...result, result: "Ports are free." }, lead)).toEqual([
      {
        type: "work.finished",
        actorId: "devops-engineer",
        taskId: "agent-session-1",
        status: "completed",
        summary: "Ports are free.",
        usage: null,
        sessionId: "agent-session-1"
      }
    ]);
  });
});

import type { RosterAgent } from "@agent-office/api";
import { describe, expect, it } from "vitest";

import { buildAgentProposal } from "./build-agent-proposal";

const TESTER: RosterAgent = {
  id: "e2e-tester",
  description: "Writes the end-to-end specs.",
  department: "qa",
  model: "sonnet",
  tools: ["Read", "Edit"],
  person: null,
  instructions: "You are the office's end-to-end tester."
};

const ROOMS = [{ id: "engineering", departments: ["frontend", "qa"] }];

describe("buildAgentProposal", () => {
  it("proposes a new agent in the room it names", () => {
    const proposal = buildAgentProposal({
      id: "proposal-1",
      proposedBy: "hr",
      input: { roomId: "testing", changing: null, note: "Check its tools.", agent: { ...TESTER, department: "e2e" } },
      rooms: ROOMS
    });

    expect(proposal).toEqual({
      id: "proposal-1",
      proposedBy: "hr",
      note: "Check its tools.",
      existing: null,
      draft: { roomId: "testing", agent: { ...TESTER, department: "e2e" } }
    });
  });

  it("keeps a department in the room that holds it", () => {
    const proposal = buildAgentProposal({
      id: "proposal-1",
      proposedBy: "hr",
      input: { roomId: "testing", changing: null, note: "", agent: TESTER },
      rooms: ROOMS
    });

    expect(proposal.draft.roomId).toBe("engineering");
  });

  it("keeps a changed agent's id, and seats an agent without a department in no room", () => {
    const proposal = buildAgentProposal({
      id: "proposal-1",
      proposedBy: "hr",
      input: { roomId: "engineering", changing: "qa-engineer", note: "", agent: { ...TESTER, department: null } },
      rooms: ROOMS
    });

    expect(proposal.existing).toBe("qa-engineer");
    expect(proposal.draft).toEqual({ roomId: null, agent: { ...TESTER, id: "qa-engineer", department: null } });
  });
});

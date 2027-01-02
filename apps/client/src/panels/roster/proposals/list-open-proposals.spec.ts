import type { AgentProposal } from "@agent-office/api";
import { describe, expect, it } from "vitest";

import { createDeskState } from "../../../office-state/create-desk-state";
import { createOfficeState } from "../../../office-state/create-office-state";
import { NEW_AGENT } from "../const";
import { listOpenProposals } from "./list-open-proposals";

const propose = (id: string, existing: string | null = null) =>
  ({
    id: `proposal-${id}`,
    proposedBy: "hr",
    note: "",
    existing,
    draft: { roomId: "lab", agent: { ...NEW_AGENT, id } }
  }) satisfies AgentProposal;

describe("listOpenProposals", () => {
  const newAgent = propose("researcher");
  const hired = propose("tester");
  const change = propose("ba-assistant", "ba-assistant");
  const desk = (id: string) =>
    [id, createDeskState({ id, kind: "agent", roomId: "lab", department: null, person: null }, true)] as const;
  const office = {
    ...createOfficeState({ rooms: [], occupants: [], coordinator: "pm", assistant: null, present: [] }),
    desks: new Map([desk("tester"), desk("ba-assistant")]),
    agentProposals: [newAgent, hired, change]
  };

  it("offers everyone the new agents nobody has hired yet", () => {
    expect(listOpenProposals(office, false)).toEqual([newAgent]);
  });

  it("offers the superadmin the changes to saved agents too", () => {
    expect(listOpenProposals(office, true)).toEqual([newAgent, change]);
  });
});

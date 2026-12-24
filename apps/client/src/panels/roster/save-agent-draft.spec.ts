import type { RosterAgent } from "@agent-office/api";
import { describe, expect, it, vi } from "vitest";

import { NEW_AGENT } from "./const";
import { saveAgentDraft } from "./save-agent-draft";

const HR: RosterAgent = { ...NEW_AGENT, id: "hr", description: "Hires", department: "hr" };

const save = async (roomId: string | null, agent: RosterAgent, existing: RosterAgent | null) => {
  const change = vi.fn().mockResolvedValue(undefined);
  await saveAgentDraft({ draft: { roomId, agent }, existing, rooms: [{ id: "lab", departments: ["qa"] }], change });

  return change.mock.calls.map(([path, method]) => `${method} ${path}`);
};

describe("saveAgentDraft", () => {
  it("saves an agent seated in the lobby because no room holds its department", async () => {
    expect(await save(null, { ...HR, description: "Hires and lets go" }, HR)).toEqual(["PUT /agents/hr"]);
  });

  it("asks for a room once the department changes to one no room was picked for", async () => {
    await expect(save(null, { ...HR, department: "people" }, HR)).rejects.toThrow("Pick a room for the people");
    await expect(save(null, HR, null)).rejects.toThrow("Pick a room for the hr department");
    const tester = { ...HR, department: "qa" };
    await expect(save(null, tester, tester)).rejects.toThrow("Pick a room for the qa department");
  });

  it("sends an agent with its room and with the agent it replaces, in one request", async () => {
    const change = vi.fn().mockResolvedValue(undefined);
    const agent = { ...HR, department: "people" };
    await saveAgentDraft({ draft: { roomId: "lab", agent }, existing: HR, rooms: [], change });

    const { id: _agentId, ...changes } = agent;
    const { id: _hrId, ...replaces } = HR;
    expect(change.mock.calls).toEqual([["/agents/hr", "PUT", { roomId: "lab", agent: changes, replaces }]]);
  });

  it("refuses a room without a department", async () => {
    await expect(save("lab", { ...HR, department: null }, HR)).rejects.toThrow("Name the agent's department");
  });

  it("hires a new agent in one request", async () => {
    expect(await save("lab", { ...HR, department: "qa" }, null)).toEqual(["POST /hires"]);
  });
});

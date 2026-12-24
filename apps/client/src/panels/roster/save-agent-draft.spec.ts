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

  it("adds a new department to its room, or creates the room, before it saves the agent", async () => {
    expect(await save("lab", HR, HR)).toEqual(["PUT /rooms/lab", "PUT /agents/hr"]);
    expect(await save("management", HR, HR)).toEqual(["POST /rooms", "PUT /agents/hr"]);
  });

  it("refuses a room without a department and a department another room holds", async () => {
    await expect(save("lab", { ...HR, department: null }, HR)).rejects.toThrow("Name the agent's department");
    await expect(save("management", { ...HR, department: "qa" }, HR)).rejects.toThrow("is in the lab room");
  });

  it("hires a new agent in one request", async () => {
    expect(await save("lab", { ...HR, department: "qa" }, null)).toEqual(["POST /hires"]);
  });
});

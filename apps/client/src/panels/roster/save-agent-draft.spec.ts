import type { RosterAgent } from "@agent-office/api";
import { describe, expect, it, vi } from "vitest";

import { NEW_AGENT } from "./const";
import { saveAgentDraft } from "./save-agent-draft";

const HR: RosterAgent = { ...NEW_AGENT, id: "hr", description: "Hires", department: "hr" };

const save = async (
  roomId: string | null,
  agent: RosterAgent,
  existing: RosterAgent | null,
  openedRoomId: string | null = null
) => {
  const change = vi.fn().mockResolvedValue(undefined);
  await saveAgentDraft({ draft: { roomId, agent }, existing, openedRoomId, change });

  return change.mock.calls.map(([path, method]) => `${method} ${path}`);
};

describe("saveAgentDraft", () => {
  it("saves an agent left where it was, in its room or in the lobby because no room holds its department", async () => {
    const changed = { ...HR, description: "Hires and lets go" };
    expect(await save(null, changed, HR)).toEqual(["PUT /agents/hr"]);
    expect(await save("lab", changed, HR, "lab")).toEqual(["PUT /agents/hr"]);
  });

  it("asks for a room for a department none was picked for", async () => {
    await expect(save(null, { ...HR, department: "people" }, HR)).rejects.toThrow("Pick a room for the people");
    await expect(save(null, HR, null)).rejects.toThrow("Pick a room for the hr department");
    await expect(save(null, HR, HR, "lab")).rejects.toThrow("Pick a room for the hr department");
  });

  it("sends an agent and its room with the ones they replace, in one request", async () => {
    const change = vi.fn().mockResolvedValue(undefined);
    const agent = { ...HR, department: "people" };
    await saveAgentDraft({ draft: { roomId: "lab", agent }, existing: HR, openedRoomId: "studio", change });

    const { id: _agentId, ...changes } = agent;
    const { id: _hrId, ...opened } = HR;
    expect(change.mock.calls).toEqual([
      ["/agents/hr", "PUT", { roomId: "lab", agent: changes, replaces: { roomId: "studio", agent: opened } }]
    ]);
  });

  it("refuses a room without a department", async () => {
    await expect(save("lab", { ...HR, department: null }, HR)).rejects.toThrow("Name the agent's department");
  });

  it("hires a new agent in one request", async () => {
    expect(await save("lab", { ...HR, department: "qa" }, null)).toEqual(["POST /hires"]);
  });
});

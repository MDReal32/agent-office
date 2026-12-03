import type { AgentDraftRequest, RosterAgent } from "@agent-office/api";
import { describe, expect, it } from "vitest";

import { buildAgentDraftPrompt } from "./build-agent-draft-prompt";

const API_PROGRAMMER: RosterAgent = {
  id: "api-programmer",
  description: "Builds the API.",
  department: "backend",
  model: null,
  tools: [],
  person: null,
  instructions: ""
};

const FIRST_REQUEST: AgentDraftRequest = {
  messages: [{ author: "founder", text: "I want someone for the React page." }],
  current: null,
  editing: null
};

describe("buildAgentDraftPrompt", () => {
  it("names the rooms, the coordinator, the other agents, the workspace's notes and the conversation", () => {
    const prompt = buildAgentDraftPrompt({
      request: FIRST_REQUEST,
      rooms: [
        { id: "engineering", departments: ["frontend", "backend"] },
        { id: "lab", departments: [] }
      ],
      agents: [API_PROGRAMMER],
      coordinator: "coordinator",
      projectNotes: "Use Yarn."
    });

    expect(prompt).toContain("- engineering: frontend, backend\n- lab: no departments yet");
    expect(prompt).toContain("The office's coordinator is coordinator");
    expect(prompt).toContain("- api-programmer (not drawn, backend): Builds the API.");
    expect(prompt).toContain("<workspace-notes>\nUse Yarn.\n</workspace-notes>");
    expect(prompt).toContain("Founder: I want someone for the React page.");
    expect(prompt).not.toContain("as it stands now");
  });

  it("shows the agent so far, the saved agent being changed, and Claude's own earlier replies", () => {
    const prompt = buildAgentDraftPrompt({
      request: {
        messages: [
          { author: "founder", text: "Change the API programmer." },
          { author: "claude", text: "What should change?" },
          { author: "founder", text: "Make it read only." }
        ],
        current: { roomId: "engineering", agent: API_PROGRAMMER },
        editing: "api-programmer"
      },
      rooms: [],
      agents: [],
      coordinator: "coordinator",
      projectNotes: null
    });

    expect(prompt).toContain("The office has no rooms yet.");
    expect(prompt).toContain("The office has no other agents yet.");
    expect(prompt).toContain("changing the saved agent api-programmer, whose id stays");
    expect(prompt).toContain('"roomId": "engineering"');
    expect(prompt).toContain(
      "Founder: Change the API programmer.\nYou: What should change?\nFounder: Make it read only."
    );
    expect(prompt).not.toContain("CLAUDE.md");
  });
});

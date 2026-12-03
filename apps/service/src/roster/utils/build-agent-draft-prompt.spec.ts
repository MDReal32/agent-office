import { describe, expect, it } from "vitest";

import { buildAgentDraftPrompt } from "./build-agent-draft-prompt";

const REQUEST = { roomId: "engineering", department: "frontend", brief: "Writes the React page." };

describe("buildAgentDraftPrompt", () => {
  it("names the room, its department, the request, the coordinator, the other agents and the workspace's notes", () => {
    const prompt = buildAgentDraftPrompt({
      request: REQUEST,
      room: { id: "engineering", departments: ["frontend", "backend"] },
      agents: [
        {
          id: "api-programmer",
          description: "Builds the API.",
          department: "backend",
          model: null,
          tools: [],
          person: null,
          instructions: ""
        }
      ],
      coordinator: "coordinator",
      projectNotes: "Use Yarn."
    });

    expect(prompt).toContain("for the engineering room, in its frontend department");
    expect(prompt).toContain("Writes the React page.");
    expect(prompt).toContain("Departments in the engineering room: frontend, backend.");
    expect(prompt).toContain("The office's coordinator is coordinator");
    expect(prompt).toContain("- api-programmer (not drawn, backend): Builds the API.");
    expect(prompt).toContain("<workspace-notes>\nUse Yarn.\n</workspace-notes>");
  });

  it("says when the office has no other agents, and leaves out notes the workspace doesn't have", () => {
    const prompt = buildAgentDraftPrompt({
      request: REQUEST,
      room: { id: "engineering", departments: [] },
      agents: [],
      coordinator: "coordinator",
      projectNotes: null
    });

    expect(prompt).toContain("Departments in the engineering room: none yet.");
    expect(prompt).toContain("The office has no other agents yet.");
    expect(prompt).not.toContain("CLAUDE.md");
  });
});

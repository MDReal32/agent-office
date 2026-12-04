import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { afterEach, beforeEach, describe, expect, it } from "vitest";

import { AgentFileInvalidError } from "../errors/agent-file-invalid.error";
import { readWorkspaceAgents } from "./read-workspace-agents";

const LOOK_JSON =
  '{"skin": "#c98e64", "hair": "short", "hairColor": "#1c1410", "top": "#0f766e", "bottom": "#1e293b", "glasses": false, "beard": true}';

describe("readWorkspaceAgents", () => {
  let agentsDirectory: string;

  beforeEach(() => {
    agentsDirectory = mkdtempSync(join(tmpdir(), "office-agents-"));
  });

  afterEach(() => {
    rmSync(agentsDirectory, { recursive: true, force: true });
  });

  const writeAgentFile = (fileName: string, frontmatter: string) => {
    writeFileSync(join(agentsDirectory, fileName), `---\n${frontmatter}---\n\nYou are an agent.\n`);
  };

  it("reads each agent's name, department and person, in the order of their files", () => {
    writeAgentFile("qa-e2e.md", "name: qa-e2e\ndepartment: qa\n");
    writeAgentFile(
      "po-proxy.md",
      `name: po-proxy\ndepartment: po\nperson:\n  name: Rashad\n  gender: male\n  look: ${LOOK_JSON}\n`
    );

    expect(readWorkspaceAgents(agentsDirectory)).toEqual([
      {
        id: "po-proxy",
        department: "po",
        person: expect.objectContaining({ name: "Rashad", gender: "male" })
      },
      { id: "qa-e2e", department: "qa", person: null }
    ]);
  });

  it("names an agent after its file when the file gives no name, and leaves its department empty", () => {
    writeAgentFile("helper.md", "description: Helps.\n");

    expect(readWorkspaceAgents(agentsDirectory)).toEqual([{ id: "helper", department: null, person: null }]);
  });

  it("skips anything but markdown files", () => {
    writeAgentFile("notes.txt", "name: notes\n");
    mkdirSync(join(agentsDirectory, "drafts.md"));

    expect(readWorkspaceAgents(agentsDirectory)).toEqual([]);
  });

  it("finds no agents when the folder isn't there", () => {
    expect(readWorkspaceAgents(join(agentsDirectory, "missing"))).toEqual([]);
  });

  it("refuses a file whose department is empty", () => {
    writeAgentFile("qa-e2e.md", "name: qa-e2e\ndepartment: ''\n");

    expect(() => readWorkspaceAgents(agentsDirectory)).toThrow(AgentFileInvalidError);
  });
});

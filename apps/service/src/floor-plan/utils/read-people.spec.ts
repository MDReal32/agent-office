import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";

import { afterEach, beforeEach, describe, expect, it } from "vitest";

import { readPeople } from "./read-people";

const personFile = (name: string) =>
  [
    "---",
    "person:",
    `  name: ${name}`,
    "  gender: female",
    '  look: {"skin": "#d8a47f", "hair": "curly", "hairColor": "#2b1b12", "top": "#d97757", "bottom": "#334155", "glasses": false, "beard": false}',
    "---",
    ""
  ].join("\n");

describe("readPeople", () => {
  let workspaceRoot: string;

  const write = (path: string, text: string) => {
    mkdirSync(dirname(join(workspaceRoot, path)), { recursive: true });
    writeFileSync(join(workspaceRoot, path), text);
  };

  beforeEach(() => {
    workspaceRoot = mkdtempSync(join(tmpdir(), "office-people-"));
  });

  afterEach(() => {
    rmSync(workspaceRoot, { recursive: true, force: true });
  });

  it("reads each agent's person from its agent file in the workspace's agents folder", () => {
    write("agents/ba-assistant.md", personFile("Nigar"));

    const people = readPeople(workspaceRoot, { agents: "agents", coordinator: { agent: "pm-coordinator" } }, [
      "ba-assistant",
      "Explore"
    ]);

    expect(people["ba-assistant"]?.name).toBe("Nigar");
    expect(people.Explore).toBeUndefined();
  });

  it("reads the coordinator's person from the file the workspace names for it", () => {
    write("docs/pm/coordinator.md", personFile("Aysel"));

    const people = readPeople(
      workspaceRoot,
      { agents: "agents", coordinator: { agent: "pm-coordinator", person: "docs/pm/coordinator.md" } },
      []
    );

    expect(people["pm-coordinator"]?.name).toBe("Aysel");
  });
});

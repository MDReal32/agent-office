import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { afterEach, beforeEach, describe, expect, it } from "vitest";

import { OFFICE_CONFIG_FILE } from "../const";
import { OfficeConfigInvalidError } from "../errors/office-config-invalid.error";
import { OfficeConfigNotFoundError } from "../errors/office-config-not-found.error";
import { loadOfficeConfig } from "./load-office-config";

const FULL_CONFIG = `
departments: docs/departments
agents: .claude/agents
coordinator:
  agent: pm-coordinator
  model: opus
  person: docs/departments/pm/roles/coordinator/README.md
  instructions: .claude/office/coordinator.md
assistant:
  person: .claude/office/assistant.md
rooms:
  management: [pm, ba]
sign-in:
  github-org: example-org
writers:
  hr-policy:
    paths: [docs/departments, .claude/agents]
    programs: [git, gh]
    commands: [yarn nx run docs:check]
    clean-checkout: true
`;

describe("loadOfficeConfig", () => {
  let workspace: string;

  const writeConfig = (text: string) => {
    mkdirSync(join(workspace, ".claude", "office"), { recursive: true });
    writeFileSync(join(workspace, OFFICE_CONFIG_FILE), text);
  };

  beforeEach(() => {
    workspace = mkdtempSync(join(tmpdir(), "office-config-"));
  });

  afterEach(() => {
    rmSync(workspace, { recursive: true, force: true });
  });

  it("reads every setting", () => {
    writeConfig(FULL_CONFIG);

    expect(loadOfficeConfig(workspace)).toEqual({
      departments: "docs/departments",
      agents: ".claude/agents",
      coordinator: {
        agent: "pm-coordinator",
        model: "opus",
        person: "docs/departments/pm/roles/coordinator/README.md",
        instructions: ".claude/office/coordinator.md"
      },
      assistant: { person: ".claude/office/assistant.md" },
      rooms: { management: ["pm", "ba"] },
      signIn: { githubOrg: "example-org" },
      writers: {
        "hr-policy": {
          paths: ["docs/departments", ".claude/agents"],
          programs: ["git", "gh"],
          commands: ["yarn nx run docs:check"],
          cleanCheckout: true
        }
      }
    });
  });

  it("fills in what a minimal config leaves out", () => {
    writeConfig("departments: docs/departments\ncoordinator:\n  agent: pm-coordinator\n");

    expect(loadOfficeConfig(workspace)).toEqual({
      departments: "docs/departments",
      agents: ".claude/agents",
      coordinator: { agent: "pm-coordinator" },
      assistant: {},
      rooms: {},
      signIn: { githubOrg: null },
      writers: {}
    });
  });

  it("gives a writer no programs or commands and no wait unless it names them", () => {
    writeConfig(
      "departments: docs/departments\ncoordinator:\n  agent: pm-coordinator\nwriters:\n  hr-policy:\n    paths: [docs]\n"
    );

    expect(loadOfficeConfig(workspace).writers).toEqual({
      "hr-policy": { paths: ["docs"], programs: [], commands: [], cleanCheckout: false }
    });
  });

  it("refuses a workspace without the config file", () => {
    expect(() => loadOfficeConfig(workspace)).toThrow(OfficeConfigNotFoundError);
  });

  it("refuses a file that is not YAML", () => {
    writeConfig("departments: [docs\n");

    expect(() => loadOfficeConfig(workspace)).toThrow(/is not valid YAML/);
  });

  it.each([
    ["a missing coordinator", "departments: docs/departments\n", /coordinator:/],
    [
      "a path outside the workspace",
      "departments: ../elsewhere\ncoordinator:\n  agent: pm-coordinator\n",
      /departments: must be a path inside the workspace/
    ],
    [
      "an absolute path",
      "departments: /etc\ncoordinator:\n  agent: pm-coordinator\n",
      /departments: must be a path inside the workspace/
    ],
    [
      "a writer without paths",
      "departments: docs\ncoordinator:\n  agent: pm-coordinator\nwriters:\n  hr-policy:\n    programs: [git]\n",
      /writers\.hr-policy\.paths:/
    ],
    [
      "a program with arguments",
      "departments: docs\ncoordinator:\n  agent: pm-coordinator\nwriters:\n  hr-policy:\n    paths: [docs]\n    programs: [git push]\n",
      /writers\.hr-policy\.programs\.0: must be a program's name/
    ],
    ["an unknown setting", "departments: docs\ncoordinator:\n  agent: pm-coordinator\nroom: {}\n", /room/]
  ])("names the first wrong field for %s", (_case, text, problem) => {
    writeConfig(text);

    expect(() => loadOfficeConfig(workspace)).toThrow(OfficeConfigInvalidError);
    expect(() => loadOfficeConfig(workspace)).toThrow(problem);
  });
});

import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { afterEach, beforeEach, describe, expect, it } from "vitest";

import { readDepartmentRoles } from "./read-department-roles";

describe("readDepartmentRoles", () => {
  let workspaceRoot: string;

  beforeEach(() => {
    workspaceRoot = mkdtempSync(join(tmpdir(), "office-departments-"));
  });

  afterEach(() => {
    rmSync(workspaceRoot, { recursive: true, force: true });
  });

  it("lists every role folder under each department", () => {
    mkdirSync(join(workspaceRoot, "docs/departments/qa/roles/e2e"), { recursive: true });
    mkdirSync(join(workspaceRoot, "docs/departments/qa/roles/browser"), { recursive: true });
    mkdirSync(join(workspaceRoot, "docs/departments/pm/roles/coordinator"), { recursive: true });
    writeFileSync(join(workspaceRoot, "docs/departments/README.md"), "");

    expect(readDepartmentRoles(workspaceRoot, "docs/departments")).toEqual(
      expect.arrayContaining([
        { department: "qa", role: "e2e", target: null },
        { department: "qa", role: "browser", target: null },
        { department: "pm", role: "coordinator", target: null }
      ])
    );
    expect(readDepartmentRoles(workspaceRoot, "docs/departments")).toHaveLength(3);
  });

  it("lists each target version beside its base role", () => {
    mkdirSync(join(workspaceRoot, "docs/departments/ba/roles/assistant/targets/store"), { recursive: true });
    mkdirSync(join(workspaceRoot, "docs/departments/ba/roles/assistant/targets/admin-panel"), { recursive: true });
    writeFileSync(join(workspaceRoot, "docs/departments/ba/roles/assistant/README.md"), "");

    const roles = readDepartmentRoles(workspaceRoot, "docs/departments");

    expect(roles).toEqual(
      expect.arrayContaining([
        { department: "ba", role: "assistant", target: null },
        { department: "ba", role: "assistant", target: "admin-panel" },
        { department: "ba", role: "assistant", target: "store" }
      ])
    );
    expect(roles).toHaveLength(3);
  });

  it("gives a department without a roles folder no roles", () => {
    mkdirSync(join(workspaceRoot, "docs/departments/hr"), { recursive: true });

    expect(readDepartmentRoles(workspaceRoot, "docs/departments")).toEqual([]);
  });

  it("returns no roles when there is no departments folder", () => {
    expect(readDepartmentRoles(workspaceRoot, "docs/departments")).toEqual([]);
  });
});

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

    expect(readDepartmentRoles(workspaceRoot)).toEqual(
      expect.arrayContaining([
        { department: "qa", role: "e2e" },
        { department: "qa", role: "browser" },
        { department: "pm", role: "coordinator" }
      ])
    );
    expect(readDepartmentRoles(workspaceRoot)).toHaveLength(3);
  });

  it("gives a department without a roles folder no roles", () => {
    mkdirSync(join(workspaceRoot, "docs/departments/hr"), { recursive: true });

    expect(readDepartmentRoles(workspaceRoot)).toEqual([]);
  });

  it("returns no roles when there is no departments folder", () => {
    expect(readDepartmentRoles(workspaceRoot)).toEqual([]);
  });
});

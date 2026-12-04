import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { afterEach, beforeEach, describe, expect, it } from "vitest";

import { OFFICE_CONFIG_FILE } from "../const";
import { WorkspaceNotFoundError } from "../errors/workspace-not-found.error";
import { findWorkspaceRoot } from "./find-workspace-root";

describe("findWorkspaceRoot", () => {
  let sandbox: string;

  const makeWorkspace = () => {
    mkdirSync(join(sandbox, ".claude", "office"), { recursive: true });
    writeFileSync(join(sandbox, OFFICE_CONFIG_FILE), "");
  };

  beforeEach(() => {
    sandbox = mkdtempSync(join(tmpdir(), "office-workspace-"));
  });

  afterEach(() => {
    rmSync(sandbox, { recursive: true, force: true });
  });

  it("answers the folder it starts in when that folder is the workspace", () => {
    makeWorkspace();

    expect(findWorkspaceRoot(sandbox)).toBe(sandbox);
  });

  it("walks up from a folder inside the workspace", () => {
    makeWorkspace();
    const inside = join(sandbox, "apps", "web", "src");
    mkdirSync(inside, { recursive: true });

    expect(findWorkspaceRoot(inside)).toBe(sandbox);
  });

  it("refuses a folder outside any workspace, saying what it looked for", () => {
    expect(() => findWorkspaceRoot(sandbox)).toThrow(WorkspaceNotFoundError);
    expect(() => findWorkspaceRoot(sandbox)).toThrow(OFFICE_CONFIG_FILE);
  });
});

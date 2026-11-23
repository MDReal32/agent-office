import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { afterEach, beforeEach, describe, expect, it } from "vitest";

import { WorkspaceRootNotFoundError } from "./errors/workspace-root-not-found.error";
import { findWorkspaceRoot } from "./find-workspace-root";

describe("findWorkspaceRoot", () => {
  let sandbox: string;

  beforeEach(() => {
    sandbox = mkdtempSync(join(tmpdir(), "office-workspace-"));
  });

  afterEach(() => {
    rmSync(sandbox, { recursive: true, force: true });
  });

  it("walks up from an app folder to the folder holding nx.json", () => {
    writeFileSync(join(sandbox, "nx.json"), "{}");
    const appDirectory = join(sandbox, "apps", "server", "office");
    mkdirSync(appDirectory, { recursive: true });

    expect(findWorkspaceRoot(appDirectory)).toBe(sandbox);
  });

  it("returns the start folder when it is the root", () => {
    writeFileSync(join(sandbox, "nx.json"), "{}");

    expect(findWorkspaceRoot(sandbox)).toBe(sandbox);
  });

  it("throws when no folder above holds nx.json", () => {
    expect(() => findWorkspaceRoot(sandbox)).toThrow(WorkspaceRootNotFoundError);
  });
});

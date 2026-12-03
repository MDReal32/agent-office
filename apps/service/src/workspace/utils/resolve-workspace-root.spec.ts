import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { afterEach, beforeEach, describe, expect, it } from "vitest";

import { WorkspaceNotFoundError } from "../errors/workspace-not-found.error";
import { resolveWorkspaceRoot } from "./resolve-workspace-root";

describe("resolveWorkspaceRoot", () => {
  let sandbox: string;

  beforeEach(() => {
    sandbox = mkdtempSync(join(tmpdir(), "office-workspace-"));
  });

  afterEach(() => {
    rmSync(sandbox, { recursive: true, force: true });
  });

  it("answers the workspace's folder", () => {
    expect(resolveWorkspaceRoot(sandbox)).toBe(sandbox);
  });

  it("refuses a path that does not exist", () => {
    expect(() => resolveWorkspaceRoot(join(sandbox, "missing"))).toThrow(WorkspaceNotFoundError);
  });

  it("refuses a file", () => {
    const file = join(sandbox, "file.txt");
    writeFileSync(file, "");

    expect(() => resolveWorkspaceRoot(file)).toThrow(WorkspaceNotFoundError);
  });
});

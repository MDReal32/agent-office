import { mkdirSync, mkdtempSync, readFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { describe, expect, it } from "vitest";

import { createWorkspaceManifest } from "./create-workspace-manifest";

describe("createWorkspaceManifest", () => {
  it("gives a folder without one a private package.json named after it, once", () => {
    const workspace = join(mkdtempSync(join(tmpdir(), "office-manifest-")), "My Office");
    mkdirSync(workspace);

    expect(createWorkspaceManifest(workspace)).toBe(true);
    expect(createWorkspaceManifest(workspace)).toBe(false);
    expect(JSON.parse(readFileSync(join(workspace, "package.json"), "utf8"))).toEqual({
      name: "my-office",
      private: true
    });
  });
});

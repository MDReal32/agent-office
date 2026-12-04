import { mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { describe, expect, it } from "vitest";

import { detectPackageManager } from "./detect-package-manager";

const createWorkspace = (lockfile?: string) => {
  const workspace = mkdtempSync(join(tmpdir(), "office-manager-"));
  if (lockfile) {
    writeFileSync(join(workspace, lockfile), "");
  }
  return workspace;
};

describe("detectPackageManager", () => {
  it("follows packageManager before any lockfile", () => {
    expect(detectPackageManager(createWorkspace("package-lock.json"), { packageManager: "pnpm@10.4.0" })).toBe("pnpm");
  });

  it("tells the package manager by its lockfile, and answers npm without one", () => {
    expect(detectPackageManager(createWorkspace("yarn.lock"), {})).toBe("yarn");
    expect(detectPackageManager(createWorkspace("bun.lock"), {})).toBe("bun");
    expect(detectPackageManager(createWorkspace(), {})).toBe("npm");
  });
});

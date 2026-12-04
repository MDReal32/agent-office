import { existsSync } from "node:fs";
import { join } from "node:path";

import { PACKAGE_MANAGER_LOCKFILES, PACKAGE_MANAGERS } from "../const";
import type { PackageManager } from "../types/package-manager";
import type { WorkspaceManifest } from "../types/workspace-manifest";

/**
 * The package manager the workspace's `package.json` names in `packageManager`, else the one whose
 * lockfile it holds, else npm.
 */
export const detectPackageManager = (workspaceRoot: string, manifest: WorkspaceManifest): PackageManager => {
  const named = PACKAGE_MANAGERS.find(manager => manifest.packageManager?.startsWith(`${manager}@`));
  if (named) {
    return named;
  }

  return PACKAGE_MANAGER_LOCKFILES.find(([lockfile]) => existsSync(join(workspaceRoot, lockfile)))?.[1] ?? "npm";
};

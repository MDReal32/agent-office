import { existsSync } from "node:fs";
import { basename, join } from "node:path";

import { PACKAGE_MANIFEST_FILE } from "../const";
import { toPackageName } from "./to-package-name";
import { writeWorkspaceManifest } from "./write-workspace-manifest";

/**
 * Gives a workspace that isn't a Node project a private `package.json` to hold the office. Answers
 * whether it created one.
 */
export const createWorkspaceManifest = (workspaceRoot: string) => {
  if (existsSync(join(workspaceRoot, PACKAGE_MANIFEST_FILE))) {
    return false;
  }

  writeWorkspaceManifest(workspaceRoot, { name: toPackageName(basename(workspaceRoot)), private: true });
  return true;
};

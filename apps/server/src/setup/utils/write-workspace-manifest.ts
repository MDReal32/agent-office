import { writeFileSync } from "node:fs";
import { join } from "node:path";

import { PACKAGE_MANIFEST_FILE } from "../const";
import type { WorkspaceManifest } from "../types/workspace-manifest";

export const writeWorkspaceManifest = (workspaceRoot: string, manifest: WorkspaceManifest) => {
  writeFileSync(join(workspaceRoot, PACKAGE_MANIFEST_FILE), `${JSON.stringify(manifest, null, 2)}\n`);
};

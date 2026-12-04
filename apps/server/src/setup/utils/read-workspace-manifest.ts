import { readFileSync } from "node:fs";
import { join } from "node:path";

import { PACKAGE_MANIFEST_FILE } from "../const";
import { workspaceManifestSchema } from "../schema/workspace-manifest.schema";

export const readWorkspaceManifest = (workspaceRoot: string) =>
  workspaceManifestSchema.parse(JSON.parse(readFileSync(join(workspaceRoot, PACKAGE_MANIFEST_FILE), "utf8")));

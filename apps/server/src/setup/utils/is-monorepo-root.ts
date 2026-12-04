import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";

import { PACKAGE_MANIFEST_FILE, PNPM_WORKSPACE_FILE } from "../const";
import { monorepoManifestSchema } from "../schema/monorepo-manifest.schema";

export const isMonorepoRoot = (directory: string) => {
  if (existsSync(join(directory, PNPM_WORKSPACE_FILE))) {
    return true;
  }

  const manifestFile = join(directory, PACKAGE_MANIFEST_FILE);
  if (!existsSync(manifestFile)) {
    return false;
  }

  return monorepoManifestSchema.safeParse(JSON.parse(readFileSync(manifestFile, "utf8"))).success;
};

import { resolve } from "node:path";

import { findMonorepoRoot } from "./find-monorepo-root";
import { readGitRoot } from "./read-git-root";

/**
 * Where setup creates an office for a folder that has none: the root of its git checkout, else the
 * root of its Node monorepo, else the folder itself.
 */
export const findNewWorkspaceRoot = async (startDirectory: string) =>
  (await readGitRoot(startDirectory)) ?? findMonorepoRoot(startDirectory) ?? resolve(startDirectory);

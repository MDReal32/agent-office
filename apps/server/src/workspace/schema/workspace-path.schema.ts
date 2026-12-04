import { isAbsolute, normalize, sep } from "node:path";

import { z } from "zod";

/**
 * A path inside the workspace, relative to its root, that `..` can't lead out of.
 */
export const workspacePathSchema = z
  .string()
  .min(1)
  .refine(path => {
    const normalized = normalize(path);
    return !isAbsolute(normalized) && normalized !== ".." && !normalized.startsWith(`..${sep}`);
  }, "must be a path inside the workspace, relative to its root");

import { z } from "zod";

/**
 * The parts of a workspace's `package.json` setup reads, keeping every other field as it is.
 */
export const workspaceManifestSchema = z.looseObject({
  packageManager: z.string().optional(),
  scripts: z.record(z.string(), z.string()).optional(),
  dependencies: z.record(z.string(), z.string()).optional(),
  devDependencies: z.record(z.string(), z.string()).optional()
});

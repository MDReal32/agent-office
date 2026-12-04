import { z } from "zod";

/**
 * A `package.json` that lists its workspaces, as npm, Yarn and Bun read them: an array of globs, or
 * Yarn's older object with `packages`.
 */
export const monorepoManifestSchema = z.looseObject({
  workspaces: z.union([z.array(z.string()), z.looseObject({ packages: z.array(z.string()) })])
});

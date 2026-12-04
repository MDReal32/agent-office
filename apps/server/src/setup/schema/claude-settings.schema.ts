import { z } from "zod";

/**
 * The part of Claude Code's settings that enables plugins, keeping every other setting as it is.
 */
export const claudeSettingsSchema = z.looseObject({
  extraKnownMarketplaces: z.record(z.string(), z.unknown()).default({}),
  enabledPlugins: z.record(z.string(), z.unknown()).default({})
});

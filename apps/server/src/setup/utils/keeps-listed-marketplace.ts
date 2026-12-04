import { officeNpmMarketplaceSchema } from "../schema/npm-marketplace.schema";
import type { MarketplaceSource } from "../types/marketplace-source";

/**
 * Whether the workspace's own marketplace entry stays: any entry does, except one for the office's
 * npm package when setup runs from that package, which follows the office's version.
 */
export const keepsListedMarketplace = (listed: unknown, source: MarketplaceSource) =>
  listed !== undefined && !(source.source === "npm" && officeNpmMarketplaceSchema.safeParse(listed).success);

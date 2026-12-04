import { z } from "zod";

import { OFFICE_PACKAGE_NAME } from "../const";

/**
 * A marketplace entry that fetches the office's own npm package, whose version setup keeps equal to
 * the office's.
 */
export const officeNpmMarketplaceSchema = z.looseObject({
  source: z.looseObject({ source: z.literal("npm"), package: z.literal(OFFICE_PACKAGE_NAME) })
});

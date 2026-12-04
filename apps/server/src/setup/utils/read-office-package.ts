import { readFileSync } from "node:fs";
import { join } from "node:path";

import { PACKAGE_MANIFEST_FILE } from "../const";
import { officePackageSchema } from "../schema/office-package.schema";
import type { OfficePackage } from "../types/office-package";

/**
 * The name and version of what the office runs from: its installed package, or this repository's
 * root in a checkout.
 */
export const readOfficePackage = (officeRoot: string): OfficePackage =>
  officePackageSchema.parse(JSON.parse(readFileSync(join(officeRoot, PACKAGE_MANIFEST_FILE), "utf8")));

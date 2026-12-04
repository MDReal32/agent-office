import { OFFICE_PACKAGE_NAME } from "../const";
import type { MarketplaceSource } from "../types/marketplace-source";
import type { OfficePackage } from "../types/office-package";

/**
 * Where Claude Code fetches the office's plugin from: the office's npm package, at the version setup
 * runs, so every machine that clones the workspace finds it; or, when the office runs from a checkout
 * of its repository, that checkout's folder, which only this machine has.
 */
export const findMarketplaceSource = (officePackage: OfficePackage, officeRoot: string): MarketplaceSource =>
  officePackage.name === OFFICE_PACKAGE_NAME
    ? { source: "npm", package: officePackage.name, version: officePackage.version }
    : { source: "directory", path: officeRoot };

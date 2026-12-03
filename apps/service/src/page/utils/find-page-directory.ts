import { existsSync } from "node:fs";
import { join } from "node:path";

import { PAGE_BUILD_PATH, PAGE_ENTRY_FILE } from "../const";

/**
 * The page's build, or null while there is none, as in development, where Vite's dev server serves
 * the page instead.
 */
export const findPageDirectory = (officeRoot: string) => {
  const pageDirectory = join(officeRoot, PAGE_BUILD_PATH);
  return existsSync(join(pageDirectory, PAGE_ENTRY_FILE)) ? pageDirectory : null;
};

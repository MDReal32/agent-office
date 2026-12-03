import { existsSync } from "node:fs";
import { dirname, join, resolve } from "node:path";

import { OFFICE_CONFIG_FILE } from "./const.js";

/**
 * The nearest folder at or above `startDirectory` holding the office's config, or null, the way the
 * office finds its workspace.
 */
export const findWorkspaceRoot = startDirectory => {
  let directory = resolve(startDirectory);
  while (!existsSync(join(directory, OFFICE_CONFIG_FILE))) {
    const parent = dirname(directory);
    if (parent === directory) {
      return null;
    }
    directory = parent;
  }

  return directory;
};

import { dirname, resolve } from "node:path";

import { isMonorepoRoot } from "./is-monorepo-root";

/**
 * The nearest folder at or above `startDirectory` that is a Node monorepo's root, or null.
 */
export const findMonorepoRoot = (startDirectory: string) => {
  let directory = resolve(startDirectory);

  while (!isMonorepoRoot(directory)) {
    const parent = dirname(directory);
    if (parent === directory) {
      return null;
    }

    directory = parent;
  }

  return directory;
};

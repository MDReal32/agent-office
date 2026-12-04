import { readdirSync, rmSync } from "node:fs";
import { join } from "node:path";

import { OUTPUT_DIRECTORY, PACKAGE_DIRECTORY, WRAPPER_DIRECTORY } from "./const.js";

/**
 * Removes the packages and packed files of an earlier run, leaving the rest of the output folder,
 * such as Cargo's builds in `dist/target`.
 */
export const removePreviousPacks = () => {
  rmSync(PACKAGE_DIRECTORY, { recursive: true, force: true });
  rmSync(WRAPPER_DIRECTORY, { recursive: true, force: true });
  const packedFiles = readdirSync(OUTPUT_DIRECTORY, { withFileTypes: true }).filter(
    entry => entry.isFile() && entry.name.endsWith(".tgz")
  );
  for (const packedFile of packedFiles) {
    rmSync(join(OUTPUT_DIRECTORY, packedFile.name));
  }
};

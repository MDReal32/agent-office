import { execFileSync } from "node:child_process";
import { join } from "node:path";

import { OUTPUT_DIRECTORY } from "./const.js";

/**
 * Packs a package's folder into the output folder and answers the packed file's path.
 */
export const packDirectory = packageDirectory => {
  const packedFile = execFileSync("npm", ["pack", "--silent", "--pack-destination", OUTPUT_DIRECTORY], {
    cwd: packageDirectory,
    encoding: "utf8"
  }).trim();

  return join(OUTPUT_DIRECTORY, packedFile);
};

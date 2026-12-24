import { execFileSync } from "node:child_process";
import { join } from "node:path";

import { PACKAGES_DIRECTORY } from "./constants.js";

/**
 * Packs a package's folder and answers its name, its version and the packed file's path.
 */
export const packDirectory = packageDirectory => {
  const output = execFileSync("npm", ["pack", "--json", "--pack-destination", PACKAGES_DIRECTORY], {
    cwd: packageDirectory,
    encoding: "utf8"
  });
  const [{ name, version, filename }] = JSON.parse(output);

  return { name, version, file: join(PACKAGES_DIRECTORY, filename) };
};

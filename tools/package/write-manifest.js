import { writeFileSync } from "node:fs";
import { join } from "node:path";

import { LICENSE } from "./constants.js";

/**
 * Writes a package's `package.json`. A scoped package is private on npm unless it says otherwise,
 * hence its public access.
 */
export const writeManifest = (packageDirectory, manifest) => {
  const contents = {
    ...manifest,
    license: LICENSE,
    publishConfig: { access: "public" }
  };
  writeFileSync(join(packageDirectory, "package.json"), `${JSON.stringify(contents, null, 2)}\n`);
};

import { cpSync } from "node:fs";
import { join } from "node:path";

import { CLI_PACKAGE_NAME, PACKAGES_DIRECTORY, WRAPPER_PACKAGE_NAME } from "./constants.js";
import { writeManifest } from "./write-manifest.js";

/**
 * The `create-agent-office` package: its command, and the office's package at the same version.
 */
export const writeWrapperPackage = version => {
  const directory = join(PACKAGES_DIRECTORY, WRAPPER_PACKAGE_NAME);
  cpSync(join(import.meta.dirname, WRAPPER_PACKAGE_NAME), directory, { recursive: true });
  writeManifest(directory, {
    name: WRAPPER_PACKAGE_NAME,
    version,
    description: "Sets up the agent office in your repository: npm create agent-office.",
    type: "module",
    bin: { [WRAPPER_PACKAGE_NAME]: "bin/create-agent-office.js" },
    engines: { node: ">=20" },
    dependencies: { [CLI_PACKAGE_NAME]: version }
  });

  return directory;
};

import { cpSync } from "node:fs";
import { join } from "node:path";

import { CLI_PACKAGE_NAME, COMMAND_NAME, PACKAGES_DIRECTORY } from "./constants.js";
import { platformPackageName } from "./platform-package-name.js";
import { writeManifest } from "./write-manifest.js";

/**
 * The package people install: the `agent-office` command, and the executable of each platform as an
 * optional dependency, of which a package manager installs the one that fits.
 */
export const writeCliPackage = (platforms, version) => {
  const directory = join(PACKAGES_DIRECTORY, "cli");
  cpSync(join(import.meta.dirname, "cli"), directory, { recursive: true });
  writeManifest(directory, {
    name: CLI_PACKAGE_NAME,
    version,
    description: "Runs Claude Code agents in your repository and draws them working in a 3D office.",
    type: "module",
    bin: { [COMMAND_NAME]: "bin/agent-office.js" },
    engines: { node: ">=20" },
    optionalDependencies: Object.fromEntries(platforms.map(platform => [platformPackageName(platform), version]))
  });

  return directory;
};

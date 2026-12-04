import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

import { COMMAND_NAME, PACKAGE_NAME, SERVER_BIN_PATH, SERVER_MANIFEST_FILE } from "./const.js";

/**
 * The package's `package.json`, made from the server's: its version, license and runtime
 * dependencies, providing the `agent-office` command. A scoped package is private on npm unless it
 * says otherwise, hence its public access.
 */
export const writePackageManifest = packageDirectory => {
  const server = JSON.parse(readFileSync(SERVER_MANIFEST_FILE, "utf8"));
  const manifest = {
    name: PACKAGE_NAME,
    version: server.version,
    description: "Runs Claude Code agents in your repository and draws them working in a 3D office.",
    license: server.license,
    type: "module",
    bin: { [COMMAND_NAME]: SERVER_BIN_PATH },
    engines: { node: ">=26" },
    dependencies: server.dependencies,
    publishConfig: { access: "public" }
  };
  writeFileSync(join(packageDirectory, "package.json"), `${JSON.stringify(manifest, null, 2)}\n`);
};

import { cpSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

import {
  PACKAGE_NAME,
  SERVER_MANIFEST_FILE,
  WRAPPER_BIN_PATH,
  WRAPPER_NAME,
  WRAPPER_SOURCE_DIRECTORY
} from "./const.js";

/**
 * The `create-agent-office` package: its command and a `package.json` that depends on the office's
 * package at the same version.
 */
export const writeWrapperPackage = wrapperDirectory => {
  const { version, license } = JSON.parse(readFileSync(SERVER_MANIFEST_FILE, "utf8"));
  cpSync(WRAPPER_SOURCE_DIRECTORY, wrapperDirectory, { recursive: true });
  const manifest = {
    name: WRAPPER_NAME,
    version,
    description: "Sets up the agent office in your repository: npm create agent-office.",
    license,
    type: "module",
    bin: { [WRAPPER_NAME]: WRAPPER_BIN_PATH },
    engines: { node: ">=26" },
    dependencies: { [PACKAGE_NAME]: version }
  };
  writeFileSync(join(wrapperDirectory, "package.json"), `${JSON.stringify(manifest, null, 2)}\n`);
};

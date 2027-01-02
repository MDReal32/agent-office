import { execFileSync } from "node:child_process";

import { COMMAND_NAME, REPOSITORY_ROOT } from "./constants.js";

/**
 * The version every package is released at: the one in `apps/server/Cargo.toml`, which the executable
 * carries, so setup installs the packages it came with.
 */
export const readOfficeVersion = () => {
  const metadata = execFileSync("cargo", ["metadata", "--no-deps", "--format-version", "1"], {
    cwd: REPOSITORY_ROOT,
    encoding: "utf8"
  });

  return JSON.parse(metadata).packages.find(({ name }) => name === COMMAND_NAME).version;
};

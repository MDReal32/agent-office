import { execFileSync } from "node:child_process";
import { join } from "node:path";

import { COMMAND_NAME, REPOSITORY_ROOT } from "./constants.js";

/**
 * Builds the office's executable for a platform and answers its path. The page's build is embedded in
 * it, so that comes first.
 */
export const buildExecutable = ({ os, rustTarget }) => {
  execFileSync("cargo", ["build", "--release", "--locked", "--package", COMMAND_NAME, "--target", rustTarget], {
    cwd: REPOSITORY_ROOT,
    stdio: "inherit"
  });
  const file = os === "win32" ? `${COMMAND_NAME}.exe` : COMMAND_NAME;

  return join(REPOSITORY_ROOT, "dist", "target", rustTarget, "release", file);
};

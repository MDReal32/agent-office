import { spawn } from "node:child_process";

import { ADD_DEV_DEPENDENCY_ARGS } from "../const";
import { OfficeInstallFailedError } from "../errors/office-install-failed.error";
import type { PackageManager } from "../types/package-manager";

/**
 * Adds the office to the workspace's dev dependencies with its package manager, showing the package
 * manager's own output. Package managers are batch files on Windows, which only a shell runs.
 */
export const installOfficePackage = (workspaceRoot: string, manager: PackageManager, packageSpec: string) => {
  const args = [...ADD_DEV_DEPENDENCY_ARGS[manager], packageSpec];
  const command = [manager, ...args].join(" ");

  return new Promise<void>((resolve, reject) => {
    const install = spawn(manager, args, { cwd: workspaceRoot, stdio: "inherit", shell: process.platform === "win32" });
    install.on("error", reject);
    install.on("close", exitCode => {
      if (exitCode === 0) {
        resolve();
        return;
      }

      reject(new OfficeInstallFailedError(command, exitCode));
    });
  });
};

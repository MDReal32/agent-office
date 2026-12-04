import { execFile } from "node:child_process";
import { promisify } from "node:util";

import { parseCheckoutStatus } from "./parse-checkout-status";

const execFileAsync = promisify(execFile);

export const readCheckoutState = async (workspaceRoot: string) => {
  const { stdout } = await execFileAsync("git", ["status", "--porcelain=v1", "--branch"], { cwd: workspaceRoot });

  return parseCheckoutStatus(stdout);
};

import { execFile } from "node:child_process";
import { promisify } from "node:util";

const execFileAsync = promisify(execFile);

/**
 * The root of the git checkout holding `directory`, or null when it isn't inside one or git isn't
 * installed.
 */
export const readGitRoot = async (directory: string) => {
  try {
    const { stdout } = await execFileAsync("git", ["rev-parse", "--show-toplevel"], { cwd: directory });
    return stdout.trim();
  } catch {
    return null;
  }
};

import { execFile } from "node:child_process";
import { promisify } from "node:util";

const execFileAsync = promisify(execFile);

const NOT_IGNORED_EXIT_CODE = 1;

export const isIgnoredByGit = async (checkout: string, path: string) => {
  try {
    await execFileAsync("git", ["check-ignore", "--quiet", path], { cwd: checkout });
    return true;
  } catch (error) {
    if (error instanceof Error && "code" in error && error.code === NOT_IGNORED_EXIT_CODE) {
      return false;
    }

    throw error;
  }
};

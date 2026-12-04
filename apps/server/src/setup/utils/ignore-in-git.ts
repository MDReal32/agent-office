import { appendFileSync, existsSync, readFileSync } from "node:fs";
import { join } from "node:path";

import { isIgnoredByGit } from "./is-ignored-by-git";

const GITIGNORE_FILE = ".gitignore";

const GIT_DIRECTORY = ".git";

/**
 * Adds `lines` to the workspace's `.gitignore`, after a blank line, when the workspace is a git
 * checkout that doesn't ignore `path` yet. Answers whether it added them.
 */
export const ignoreInGit = async (workspaceRoot: string, path: string, lines: string[]) => {
  if (!existsSync(join(workspaceRoot, GIT_DIRECTORY)) || (await isIgnoredByGit(workspaceRoot, path))) {
    return false;
  }

  const gitignoreFile = join(workspaceRoot, GITIGNORE_FILE);
  const current = existsSync(gitignoreFile) ? readFileSync(gitignoreFile, "utf8") : "";
  const added = current ? ["", ...lines] : lines;
  const lineBreak = current && !current.endsWith("\n") ? "\n" : "";
  appendFileSync(gitignoreFile, `${lineBreak}${added.join("\n")}\n`);

  return true;
};

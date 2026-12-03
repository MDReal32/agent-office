import { appendFileSync, existsSync, readFileSync } from "node:fs";
import { join } from "node:path";

import { DATABASE_FILE_NAME } from "../../database/const";
import { DATABASE_IGNORE_LINES } from "../const";
import { isIgnoredByGit } from "./is-ignored-by-git";

const GITIGNORE_FILE = ".gitignore";

const GIT_DIRECTORY = ".git";

/**
 * Adds the database to the workspace's `.gitignore` when the workspace is a git checkout that doesn't
 * ignore it yet, after a blank line. Answers whether it added it.
 */
export const ignoreDatabaseInGit = async (workspaceRoot: string) => {
  if (!existsSync(join(workspaceRoot, GIT_DIRECTORY)) || (await isIgnoredByGit(workspaceRoot, DATABASE_FILE_NAME))) {
    return false;
  }

  const gitignoreFile = join(workspaceRoot, GITIGNORE_FILE);
  const current = existsSync(gitignoreFile) ? readFileSync(gitignoreFile, "utf8") : "";
  const lines = current ? ["", ...DATABASE_IGNORE_LINES] : DATABASE_IGNORE_LINES;
  const lineBreak = current && !current.endsWith("\n") ? "\n" : "";
  appendFileSync(gitignoreFile, `${lineBreak}${lines.join("\n")}\n`);

  return true;
};

import { execFileSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

import { DISCONNECTED_FOLDER } from "./const.js";

/** What git says in a folder, or an empty text when it has nothing to say there and exits with an error for it. */
export const readGit = (directory, ...words) => {
  try {
    return execFileSync("git", words, { cwd: directory, stdio: ["ignore", "pipe", "pipe"], encoding: "utf8" }).trim();
  } catch {
    return "";
  }
};

const readFile = file => (existsSync(file) ? readFileSync(file, "utf8") : "");

const listFolder = folder => (existsSync(folder) ? readdirSync(folder).sort() : []);

/**
 * What an office home holds of its repositories: its last commit, its files that say which repositories it has, what
 * git still has to commit, the folders in `repos/` and the folders it keeps of disconnected repositories.
 */
export const readHome = workspace => ({
  head: readGit(workspace, "rev-parse", "HEAD"),
  subject: readGit(workspace, "log", "-1", "--format=%s"),
  status: readGit(workspace, "status", "--porcelain"),
  officeConfig: readFile(join(workspace, "office.yml")),
  modules: readFile(join(workspace, ".gitmodules")),
  moduleSettings: readGit(workspace, "config", "--get-regexp", "^submodule\\."),
  tracked: readGit(workspace, "ls-files", "--stage"),
  repositories: listFolder(join(workspace, "repos")),
  kept: listFolder(join(workspace, DISCONNECTED_FOLDER))
});

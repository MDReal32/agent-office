import { execFileSync } from "node:child_process";
import { cpSync, mkdirSync, rmSync } from "node:fs";
import { join } from "node:path";

import { EXAMPLE_WORKSPACE, REPOSITORY_ROOT } from "./const.js";
import { installClaudeStandIn } from "./install-claude-stand-in.js";

/**
 * A home folder and a workspace of its own for each port, made anew, so that trying the office touches neither the
 * person's own offices nor what they are signed in to.
 */
export const prepareTryFolder = port => {
  const folder = join(REPOSITORY_ROOT, "dist", "try-office", port);
  const home = join(folder, "home");
  const workspace = join(folder, "workspace");
  rmSync(folder, { recursive: true, force: true });
  mkdirSync(home, { recursive: true });
  cpSync(EXAMPLE_WORKSPACE, workspace, { recursive: true });
  installClaudeStandIn(home);

  const git = (...words) => execFileSync("git", words, { cwd: workspace, stdio: "ignore" });
  git("init", "--initial-branch", "main");
  git("add", "--all");
  git("-c", "user.name=Example", "-c", "user.email=owner@example.org", "commit", "--message", "chore: begin");

  return { home, workspace, databaseFile: join(workspace, "agent-office.db") };
};

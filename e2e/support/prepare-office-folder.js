import { execFileSync } from "node:child_process";
import { appendFileSync, cpSync, mkdirSync, mkdtempSync, realpathSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { installClaudeStandIn } from "../../tools/try-office/install-claude-stand-in.js";
import { EXAMPLE_WORKSPACE } from "./const.js";

/**
 * A home folder and a workspace of its own in the temporary folder, so that an office under test touches neither the
 * repository nor the person's own offices. The stand-in for Claude Code is in its home. `projects` are the projects
 * the office works on by itself, each with its directory in the workspace: with one, what the owner writes in the chat
 * is read as the office's own work reads it, and without any it all goes to the coordinator.
 */
export const prepareOfficeFolder = ({ projects = {} } = {}) => {
  const folder = mkdtempSync(join(realpathSync(tmpdir()), "agent-office-e2e-"));
  const home = join(folder, "home");
  const workspace = join(folder, "workspace");
  mkdirSync(home);
  cpSync(EXAMPLE_WORKSPACE, workspace, { recursive: true });
  installClaudeStandIn(home);

  const names = Object.keys(projects);
  if (names.length > 0) {
    const lines = names.flatMap(name => [`    ${name}:`, `      directory: ${projects[name]}`]);
    appendFileSync(
      join(workspace, ".claude", "office", "office.yml"),
      ["work:", "  projects:", ...lines, ""].join("\n")
    );
    for (const name of names) {
      mkdirSync(join(workspace, projects[name]), { recursive: true });
    }
  }

  const git = (...words) => execFileSync("git", words, { cwd: workspace, stdio: ["ignore", "ignore", "pipe"] });
  git("init", "--initial-branch", "main");
  git("add", "--all");
  git(
    "-c",
    "user.name=Example",
    "-c",
    "user.email=owner@example.org",
    "-c",
    "commit.gpgsign=false",
    "commit",
    "--message",
    "chore: begin"
  );

  return { folder, home, workspace, databaseFile: join(workspace, "agent-office.db") };
};

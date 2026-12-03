import { existsSync, mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";

import { Inject, Injectable, Logger } from "@nestjs/common";

import { OFFICE_CONFIG_FILE, WORKSPACE_ROOT } from "../workspace/const";
import { HIRE_WORKTREE_PREFIX, RUN_PROGRAM } from "./const";
import { BaseConfigMissingException } from "./exceptions/base-config-missing.exception";
import type { HireChange } from "./types/hire-change";
import type { HireDescription } from "./types/hire-description";
import type { RunProgram } from "./types/run-program";
import { readPullRequestNumber } from "./utils/read-pull-request-number";
import { writeRoomDepartments } from "./utils/write-room-departments";

const REMOTE = "origin";
const REMOTE_HEAD = `refs/remotes/${REMOTE}/HEAD`;

/**
 * Opens a hire's pull request with git and the GitHub CLI as this machine is signed in. The change is
 * made in a worktree of its own, branched from the remote's default branch, so the founder's checkout
 * and its uncommitted work are never touched.
 */
@Injectable()
export class HirePullRequestService {
  private readonly logger = new Logger(HirePullRequestService.name);

  constructor(
    @Inject(WORKSPACE_ROOT) private readonly workspaceRoot: string,
    @Inject(RUN_PROGRAM) private readonly run: RunProgram
  ) {}

  async readBaseBranch() {
    const head = await this.run("git", ["symbolic-ref", "--short", REMOTE_HEAD], this.workspaceRoot);

    return head.slice(`${REMOTE}/`.length);
  }

  async open(change: HireChange, baseBranch: string, description: HireDescription) {
    await this.run("git", ["fetch", REMOTE, baseBranch], this.workspaceRoot);
    const worktree = mkdtempSync(join(tmpdir(), HIRE_WORKTREE_PREFIX));
    await this.run(
      "git",
      ["worktree", "add", "-b", description.branch, worktree, `${REMOTE}/${baseBranch}`],
      this.workspaceRoot
    );
    try {
      this.writeChange(worktree, change, baseBranch);
      await this.run("git", ["add", "--", ...this.changedPaths(change)], worktree);
      await this.run("git", ["commit", "-m", description.commitMessage], worktree);
      await this.run("git", ["push", "--set-upstream", REMOTE, description.branch], worktree);
      const url = await this.run(
        "gh",
        [
          "pr",
          "create",
          "--base",
          baseBranch,
          "--head",
          description.branch,
          "--title",
          description.title,
          "--body",
          description.body
        ],
        worktree
      );

      return { number: readPullRequestNumber(url), url };
    } finally {
      await this.removeWorktree(worktree, description.branch);
    }
  }

  private writeChange(worktree: string, change: HireChange, baseBranch: string) {
    const agentPath = join(worktree, change.agentPath);
    mkdirSync(dirname(agentPath), { recursive: true });
    writeFileSync(agentPath, change.agentFile);
    if (!change.room) {
      return;
    }

    const configFile = join(worktree, OFFICE_CONFIG_FILE);
    if (!existsSync(configFile)) {
      throw new BaseConfigMissingException(baseBranch, OFFICE_CONFIG_FILE);
    }
    writeRoomDepartments(configFile, change.room);
  }

  private changedPaths(change: HireChange) {
    return change.room ? [change.agentPath, OFFICE_CONFIG_FILE] : [change.agentPath];
  }

  private async removeWorktree(worktree: string, branch: string) {
    try {
      await this.run("git", ["worktree", "remove", "--force", worktree], this.workspaceRoot);
      await this.run("git", ["branch", "-D", branch], this.workspaceRoot);
    } catch (error) {
      this.logger.warn(`The hire's worktree at ${worktree} or its branch ${branch} was left behind: ${error}`);
    }
  }
}

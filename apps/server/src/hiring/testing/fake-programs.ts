import { cpSync } from "node:fs";

import type { RunProgram } from "../types/run-program";
import type { ProgramCall } from "./program-call";

export const FAKE_PULL_REQUEST_URL = "https://github.com/example-org/workspace/pull/7";

/**
 * Answers for git and the GitHub CLI: the remote's default branch is `main`, a new worktree is a copy
 * of the workspace, and a new pull request is number 7. Every call is kept in `calls`.
 */
export const fakePrograms =
  (workspaceRoot: string, calls: ProgramCall[]): RunProgram =>
  async (program, args, cwd) => {
    calls.push({ program, args, cwd });
    if (args[0] === "symbolic-ref") {
      return "origin/main";
    }
    if (args[0] === "worktree" && args[1] === "add") {
      cpSync(workspaceRoot, args[4] ?? "", { recursive: true });
    }
    if (program === "gh" && args[1] === "create") {
      return FAKE_PULL_REQUEST_URL;
    }
    if (program === "gh" && args[1] === "view") {
      return "OPEN";
    }

    return "";
  };

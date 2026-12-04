import { execFileSync } from "node:child_process";
import { cpSync, existsSync, mkdtempSync, readFileSync, statSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { openDatabase } from "../database/utils/open-database";
import { readSavedSettings } from "../settings/utils/read-saved-settings";
import { TEST_WORKSPACE_ROOT } from "../testing/const";
import { findOfficeRoot } from "../workspace/utils/find-office-root";
import { runSetup } from "./run-setup";
import { answerGithubCheck } from "./testing/answer-github-check";
import { createScriptedPrompter } from "./testing/create-scripted-prompter";

const OFFICE_ROOT = findOfficeRoot(import.meta.dirname);

const FIRST_ANSWERS = ["http://localhost:4100", "", "Iv1.wrong", "wrong", "Iv1.right", "right-secret", "token", "tok"];

const createWorkspace = () => {
  const workspace = mkdtempSync(join(tmpdir(), "office-setup-"));
  cpSync(TEST_WORKSPACE_ROOT, workspace, { recursive: true });
  execFileSync("git", ["init", "--quiet"], { cwd: workspace });
  return workspace;
};

const readSaved = (workspace: string) => {
  const { database } = openDatabase(join(workspace, "agent-office.db"));
  try {
    return readSavedSettings(database);
  } finally {
    database.close();
  }
};

const setUp = (workspace: string, answers: string[], environment: NodeJS.ProcessEnv = {}) => {
  const scripted = createScriptedPrompter(answers);
  const run = runSetup({
    prompter: scripted.prompter,
    startDirectory: workspace,
    officeRoot: OFFICE_ROOT,
    environment
  });
  return { ...scripted, run };
};

describe("runSetup", () => {
  beforeEach(() => {
    vi.stubGlobal("fetch", vi.fn(answerGithubCheck));
  });

  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it("asks again for a GitHub App that GitHub refuses, then saves every answer", async () => {
    const workspace = createWorkspace();
    const { run, said, remaining } = setUp(workspace, FIRST_ANSWERS);
    await run;

    expect(remaining).toEqual([]);
    expect(said).toContain("  GitHub refused this client ID and secret. Check them and try again.");
    expect(said).toContain("  - Callback URL: http://localhost:4100/ooauth2/callback/github");
    expect(readSaved(workspace)).toEqual({
      officeUrl: "http://localhost:4100",
      githubHost: "github.com",
      githubClientId: "Iv1.right",
      githubClientSecret: "right-secret",
      claudeCredential: "token",
      claudeToken: "tok"
    });
    expect(statSync(join(workspace, "agent-office.db")).mode & 0o777).toBe(0o600);
  });

  it("never takes in the office's old data folder, which belongs to another workspace", async () => {
    const workspace = createWorkspace();
    await setUp(workspace, FIRST_ANSWERS).run;

    const { database } = openDatabase(join(workspace, "agent-office.db"));
    try {
      expect(database.prepare("SELECT COUNT(*) AS count FROM chat_messages").get()).toEqual({ count: 0 });
      expect(database.prepare("SELECT COUNT(*) AS count FROM superadmin").get()).toEqual({ count: 0 });
    } finally {
      database.close();
    }
  });

  it("ignores the database in git and writes HR into the workspace's agents", async () => {
    const workspace = createWorkspace();
    await setUp(workspace, FIRST_ANSWERS).run;

    expect(readFileSync(join(workspace, ".gitignore"), "utf8")).toContain("agent-office.db\n");
    expect(existsSync(join(workspace, ".claude/agents/hr.md"))).toBe(true);
  });

  it("keeps every saved answer when run again with Enter only, and names an overriding variable", async () => {
    const workspace = createWorkspace();
    await setUp(workspace, FIRST_ANSWERS).run;
    const saved = readSaved(workspace);

    const { run, said } = setUp(workspace, ["", "", "", "", "", ""], { AGENT_OFFICE_URL: "http://localhost:4200" });
    await run;

    expect(readSaved(workspace)).toEqual(saved);
    expect(said).toContain("Kept the workspace's own hr.md");
    expect(said).toContain("Note: AGENT_OFFICE_URL is set in the environment and overrides the saved setting.");
  });

  it("refuses to run outside a workspace, saving nothing", async () => {
    const outside = mkdtempSync(join(tmpdir(), "office-setup-"));

    await expect(setUp(outside, []).run).rejects.toThrow(/no workspace/);
    expect(existsSync(join(outside, "agent-office.db"))).toBe(false);
  });
});

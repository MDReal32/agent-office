import { execFileSync } from "node:child_process";
import {
  cpSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  realpathSync,
  statSync,
  writeFileSync
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { openDatabase } from "../database/utils/open-database";
import { readSavedSettings } from "../settings/utils/read-saved-settings";
import { TEST_WORKSPACE_ROOT } from "../testing/const";
import { findOfficeRoot } from "../workspace/utils/find-office-root";
import { loadOfficeConfig } from "../workspace/utils/load-office-config";
import { runSetup } from "./run-setup";
import { answerGithubCheck } from "./testing/answer-github-check";
import { createScriptedPrompter } from "./testing/create-scripted-prompter";

const OFFICE_ROOT = findOfficeRoot(import.meta.dirname);

const FIRST_ANSWERS = [
  "http://localhost:4100",
  "",
  "",
  "Iv1.wrong",
  "wrong",
  "Iv1.right",
  "right-secret",
  "token",
  "tok"
];

const FRESH_ANSWERS = ["", "", "", "new-org", "Iv1.right", "right-secret", ""];

const createFolder = () => realpathSync(mkdtempSync(join(tmpdir(), "office-setup-")));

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

    const { run, said } = setUp(workspace, ["", "", "", "", "", "", ""], { AGENT_OFFICE_URL: "http://localhost:4200" });
    await run;

    expect(readSaved(workspace)).toEqual(saved);
    expect(said).toContain("Kept the workspace's own hr.md");
    expect(said).toContain("Note: AGENT_OFFICE_URL is set in the environment and overrides the saved setting.");
  });

  it("creates an office at the root of the git checkout it runs in, when there is none", async () => {
    const repository = createFolder();
    execFileSync("git", ["init", "--quiet"], { cwd: repository });
    const subfolder = join(repository, "packages/app");
    mkdirSync(subfolder, { recursive: true });

    const { run, said, remaining } = setUp(subfolder, FRESH_ANSWERS);
    await run;

    expect(remaining).toEqual([]);
    expect(said).toContain(`No office here yet. Setup would make ${repository} its workspace.`);
    expect(loadOfficeConfig(repository)).toMatchObject({
      coordinator: { agent: "coordinator" },
      signIn: { githubOrg: "new-org" }
    });
    expect(existsSync(join(repository, "agent-office.db"))).toBe(true);
    expect(existsSync(join(repository, ".claude/agents/hr.md"))).toBe(true);
    expect(JSON.parse(readFileSync(join(repository, ".claude/settings.json"), "utf8"))).toEqual({
      extraKnownMarketplaces: { "agent-office": { source: { source: "directory", path: OFFICE_ROOT } } },
      enabledPlugins: { "agent-office@agent-office": true }
    });
  });

  it("creates it at the root of a Node monorepo outside git", async () => {
    const monorepo = createFolder();
    writeFileSync(join(monorepo, "package.json"), JSON.stringify({ workspaces: ["packages/*"] }));
    const subfolder = join(monorepo, "packages/app");
    mkdirSync(subfolder, { recursive: true });

    await setUp(subfolder, FRESH_ANSWERS).run;

    expect(existsSync(join(monorepo, ".claude/office/office.yml"))).toBe(true);
    expect(existsSync(join(subfolder, ".claude"))).toBe(false);
  });

  it("creates it in the folder it runs in outside git and monorepos", async () => {
    const folder = createFolder();

    await setUp(folder, FRESH_ANSWERS).run;

    expect(existsSync(join(folder, ".claude/office/office.yml"))).toBe(true);
  });

  it("writes nothing when the owner doesn't want an office there", async () => {
    const folder = createFolder();

    await expect(setUp(folder, ["no"]).run).rejects.toThrow("Setup stopped. Nothing was saved.");
    expect(existsSync(join(folder, ".claude"))).toBe(false);
    expect(existsSync(join(folder, "agent-office.db"))).toBe(false);
  });
});

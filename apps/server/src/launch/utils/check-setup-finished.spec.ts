import { cpSync, existsSync, mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { describe, expect, it } from "vitest";

import { openDatabase } from "../../database/utils/open-database";
import { saveSettings } from "../../settings/utils/save-settings";
import { TEST_WORKSPACE_ROOT } from "../../testing/const";
import { SetupUnfinishedError } from "../errors/setup-unfinished.error";
import { checkSetupFinished } from "./check-setup-finished";

const GITHUB_APP = { githubClientId: "Iv1.app", githubClientSecret: "secret" };

const createWorkspace = () => {
  const workspace = mkdtempSync(join(tmpdir(), "office-launch-"));
  cpSync(TEST_WORKSPACE_ROOT, workspace, { recursive: true });
  return workspace;
};

describe("checkSetupFinished", () => {
  it("refuses a workspace setup never ran in, without creating its database", () => {
    const workspace = createWorkspace();

    expect(() => checkSetupFinished(workspace, {})).toThrow(SetupUnfinishedError);
    expect(existsSync(join(workspace, "agent-office.db"))).toBe(false);
  });

  it("accepts the GitHub App setup saved", () => {
    const workspace = createWorkspace();
    const { database } = openDatabase(join(workspace, "agent-office.db"));
    saveSettings(database, GITHUB_APP);
    database.close();

    expect(() => checkSetupFinished(workspace, {})).not.toThrow();
  });

  it("accepts a GitHub App given by the office's variables, for a server deployment", () => {
    const workspace = createWorkspace();
    const environment = {
      AGENT_OFFICE_GITHUB_CLIENT_ID: GITHUB_APP.githubClientId,
      AGENT_OFFICE_GITHUB_CLIENT_SECRET: GITHUB_APP.githubClientSecret
    };

    expect(() => checkSetupFinished(workspace, environment)).not.toThrow();
  });
});

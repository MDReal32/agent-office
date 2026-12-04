import { join } from "node:path";

import { DATABASE_FILE_NAME } from "../database/const";
import { openOfficeDatabase } from "../database/utils/open-office-database";
import { readSavedSettings } from "../settings/utils/read-saved-settings";
import { resolveOfficeSettings } from "../settings/utils/resolve-office-settings";
import { saveSettings } from "../settings/utils/save-settings";
import { findWorkspaceRoot } from "../workspace/utils/find-workspace-root";
import { loadOfficeConfig } from "../workspace/utils/load-office-config";
import { START_COMMAND } from "./const";
import { askClaudeCredential } from "./steps/ask-claude-credential";
import { askGithubApp } from "./steps/ask-github-app";
import { askGithubHost } from "./steps/ask-github-host";
import { askOfficeUrl } from "./steps/ask-office-url";
import type { SetupContext } from "./types/setup-context";
import { findSettingOverrides } from "./utils/find-setting-overrides";
import { ignoreDatabaseInGit } from "./utils/ignore-database-in-git";
import { writeStartingAgents } from "./utils/write-starting-agents";

/**
 * `agent-office setup`: finds the workspace, opens its database, asks for each setting with the saved
 * answer as its default, writes the starting agents and saves the answers, which it checks first.
 */
export const runSetup = async ({ prompter, startDirectory, officeRoot, environment }: SetupContext) => {
  const workspaceRoot = findWorkspaceRoot(startDirectory);
  const config = loadOfficeConfig(workspaceRoot);
  prompter.say(`Workspace: ${workspaceRoot}`);

  const database = openOfficeDatabase(join(workspaceRoot, DATABASE_FILE_NAME), null);
  try {
    prompter.say(`Database: ${join(workspaceRoot, DATABASE_FILE_NAME)}, readable by you only`);
    if (await ignoreDatabaseInGit(workspaceRoot)) {
      prompter.say(`Added ${DATABASE_FILE_NAME} to the workspace's .gitignore`);
    }

    const saved = readSavedSettings(database);
    const officeUrl = await askOfficeUrl(prompter, saved);
    const githubHost = await askGithubHost(prompter, saved);
    const githubApp = await askGithubApp(
      prompter,
      { host: githubHost, officeUrl, githubOrg: config.signIn.githubOrg },
      saved
    );
    const claude = await askClaudeCredential(prompter, saved);
    const settings = { officeUrl, githubHost, ...githubApp, ...claude };
    resolveOfficeSettings(settings, {});

    prompter.say("");
    for (const { fileName, written } of writeStartingAgents(officeRoot, join(workspaceRoot, config.agents))) {
      prompter.say(written ? `Wrote ${fileName} to ${config.agents}` : `Kept the workspace's own ${fileName}`);
    }

    saveSettings(database, settings);
    prompter.say("Saved the settings.");
    for (const variable of findSettingOverrides(environment)) {
      prompter.say(`Note: ${variable} is set in the environment and overrides the saved setting.`);
    }

    prompter.say(`\nStart the office with \`${START_COMMAND}\` in the workspace.`);
  } finally {
    database.close();
  }
};

import { join } from "node:path";

import { DATABASE_FILE_NAME } from "../database/const";
import { openOfficeDatabase } from "../database/utils/open-office-database";
import { readSavedSettings } from "../settings/utils/read-saved-settings";
import { resolveOfficeSettings } from "../settings/utils/resolve-office-settings";
import { saveSettings } from "../settings/utils/save-settings";
import { loadOfficeConfig } from "../workspace/utils/load-office-config";
import { CLAUDE_SETTINGS_FILE, DATABASE_IGNORE_LINES } from "./const";
import { askClaudeCredential } from "./steps/ask-claude-credential";
import { askGithubApp } from "./steps/ask-github-app";
import { askGithubHost } from "./steps/ask-github-host";
import { askGithubOrg } from "./steps/ask-github-org";
import { askOfficeUrl } from "./steps/ask-office-url";
import { installOfficeLocally } from "./steps/install-office-locally";
import { locateWorkspace } from "./steps/locate-workspace";
import type { SetupContext } from "./types/setup-context";
import { enableOfficePlugin } from "./utils/enable-office-plugin";
import { findMarketplaceSource } from "./utils/find-marketplace-source";
import { findSettingOverrides } from "./utils/find-setting-overrides";
import { findStartCommand } from "./utils/find-start-command";
import { ignoreInGit } from "./utils/ignore-in-git";
import { readOfficePackage } from "./utils/read-office-package";
import { writeGithubOrg } from "./utils/write-github-org";
import { writeStartingAgents } from "./utils/write-starting-agents";

/**
 * `agent-office setup`: finds the workspace, or creates one with the owner's agreement, opens its
 * database, asks for each setting with the saved answer as its default, writes the starting agents,
 * enables the office's plugin, saves the answers, which it checks first, and installs the office into
 * the workspace when it runs from the office's package.
 */
export const runSetup = async ({ prompter, startDirectory, officeRoot, environment }: SetupContext) => {
  const workspaceRoot = await locateWorkspace(prompter, startDirectory);
  const config = loadOfficeConfig(workspaceRoot);
  prompter.say(`Workspace: ${workspaceRoot}`);

  const database = openOfficeDatabase(join(workspaceRoot, DATABASE_FILE_NAME), null);
  try {
    prompter.say(`Database: ${join(workspaceRoot, DATABASE_FILE_NAME)}, readable by you only`);
    if (await ignoreInGit(workspaceRoot, DATABASE_FILE_NAME, DATABASE_IGNORE_LINES)) {
      prompter.say(`Added ${DATABASE_FILE_NAME} to the workspace's .gitignore`);
    }

    const saved = readSavedSettings(database);
    const officeUrl = await askOfficeUrl(prompter, saved);
    const githubHost = await askGithubHost(prompter, saved);
    const githubOrg = await askGithubOrg(prompter, config.signIn.githubOrg);
    const githubApp = await askGithubApp(prompter, { host: githubHost, officeUrl, githubOrg }, saved);
    const claude = await askClaudeCredential(prompter, saved);
    const settings = { officeUrl, githubHost, ...githubApp, ...claude };
    resolveOfficeSettings(settings, {});

    prompter.say("");
    if (githubOrg !== config.signIn.githubOrg) {
      writeGithubOrg(workspaceRoot, githubOrg);
      prompter.say(`Set ${githubOrg} as the organization whose members may enter`);
    }

    for (const { fileName, written } of writeStartingAgents(officeRoot, join(workspaceRoot, config.agents))) {
      prompter.say(written ? `Wrote ${fileName} to ${config.agents}` : `Kept the workspace's own ${fileName}`);
    }

    const officePackage = readOfficePackage(officeRoot);
    if (enableOfficePlugin(workspaceRoot, findMarketplaceSource(officePackage, officeRoot))) {
      prompter.say(`Enabled the office's plugin in ${CLAUDE_SETTINGS_FILE}`);
    }

    saveSettings(database, settings);
    prompter.say("Saved the settings.");
    await installOfficeLocally(prompter, workspaceRoot, officePackage, environment);
    for (const variable of findSettingOverrides(environment)) {
      prompter.say(`Note: ${variable} is set in the environment and overrides the saved setting.`);
    }

    prompter.say(`\nStart the office with \`${findStartCommand(officePackage)}\` in the workspace.`);
  } finally {
    database.close();
  }
};

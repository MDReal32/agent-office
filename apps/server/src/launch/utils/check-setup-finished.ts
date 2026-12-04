import { findGithubApp } from "../../auth/utils/find-github-app";
import { resolveOfficeSettings } from "../../settings/utils/resolve-office-settings";
import { loadOfficeConfig } from "../../workspace/utils/load-office-config";
import { SetupUnfinishedError } from "../errors/setup-unfinished.error";
import { readWorkspaceSettings } from "./read-workspace-settings";

/**
 * Refuses to start an office nobody could sign in to: it needs a GitHub App, saved by setup or given
 * by `AGENT_OFFICE_` variables, and the GitHub organization in `office.yml`.
 */
export const checkSetupFinished = (workspaceRoot: string, environment: NodeJS.ProcessEnv) => {
  const settings = resolveOfficeSettings(readWorkspaceSettings(workspaceRoot), environment);
  if (!findGithubApp(loadOfficeConfig(workspaceRoot).signIn.githubOrg, settings)) {
    throw new SetupUnfinishedError(workspaceRoot);
  }
};

import { GITHUB_CALLBACK_PATH } from "@agent-office/api";

import type { OfficeSettings } from "../../settings/types/office-settings";

/**
 * Answers null while the GitHub App or the workspace's organization isn't configured. The office
 * still starts then, but nobody can sign in to it. GitHub sends people back to the office's own
 * address, where it serves the page.
 */
export const findGithubApp = (
  githubOrg: string | null,
  settings: Pick<OfficeSettings, "githubClientId" | "githubClientSecret" | "officeUrl">
) => {
  if (!settings.githubClientId || !settings.githubClientSecret || !githubOrg) {
    return null;
  }

  return {
    githubOrg,
    clientId: settings.githubClientId,
    clientSecret: settings.githubClientSecret,
    redirectUri: new URL(GITHUB_CALLBACK_PATH, settings.officeUrl).href
  };
};

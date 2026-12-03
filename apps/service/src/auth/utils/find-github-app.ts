import { GITHUB_CALLBACK_PATH } from "@agent-office/api";

import { env } from "../../env";

/**
 * Answers null while the GitHub App or the workspace's organization isn't configured. The office
 * still starts then, but nobody can sign in to it. GitHub sends people back to the page, which the
 * service itself serves unless `OFFICE_URL` names Vite's dev server.
 */
export const findGithubApp = (githubOrg: string | null) => {
  if (!env.GITHUB_APP_CLIENT_ID || !env.GITHUB_APP_CLIENT_SECRET || !githubOrg) {
    return null;
  }

  return {
    githubOrg,
    clientId: env.GITHUB_APP_CLIENT_ID,
    clientSecret: env.GITHUB_APP_CLIENT_SECRET,
    redirectUri: new URL(GITHUB_CALLBACK_PATH, env.OFFICE_URL ?? env.OFFICE_API_URL).href
  };
};

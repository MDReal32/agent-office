import { GITHUB_CALLBACK_PATH } from "@example-org/office-api";

import { env } from "../../env";

/**
 * Answers null while the GitHub App isn't configured, so the office still starts and the root
 * account can still sign in.
 */
export const findGithubApp = () => {
  if (!env.GITHUB_APP_CLIENT_ID || !env.GITHUB_APP_CLIENT_SECRET) {
    return null;
  }

  return {
    clientId: env.GITHUB_APP_CLIENT_ID,
    clientSecret: env.GITHUB_APP_CLIENT_SECRET,
    redirectUri: new URL(GITHUB_CALLBACK_PATH, env.OFFICE_URL).href
  };
};

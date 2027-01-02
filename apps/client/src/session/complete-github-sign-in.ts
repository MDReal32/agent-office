import { type GithubTokenRequest, OFFICE_AUTH_ROUTE, type OfficeSession } from "@agent-office/api";

import { GITHUB_STATE_KEY } from "./const";
import { describeAuthFailure } from "./describe-auth-failure";
import { postOfficeAuth } from "./post-office-auth";
import type { StoredSession } from "./types/stored-session";

/**
 * The state is removed as it is read, since the office accepts each one once. A callback without a
 * code, or with a state this tab did not start, is refused before anything is sent.
 */
export const completeGithubSignIn = async (search: string) => {
  const expectedState = sessionStorage.getItem(GITHUB_STATE_KEY);
  sessionStorage.removeItem(GITHUB_STATE_KEY);

  const params = new URLSearchParams(search);
  if (params.has("error")) {
    throw new Error("GitHub sign-in was cancelled.");
  }

  const code = params.get("code");
  const state = params.get("state");
  if (!code || !state || state !== expectedState) {
    throw new Error("The GitHub sign-in could not be verified. Start it again.");
  }

  const request: GithubTokenRequest = { code, state };
  const response = await postOfficeAuth(OFFICE_AUTH_ROUTE.githubToken, request);
  if (!response.ok) {
    throw new Error(describeAuthFailure(response.status, "GitHub sign-in expired or was refused. Start it again."));
  }

  const { accessToken, superadmin }: OfficeSession = await response.json();
  const session: StoredSession = { accessToken, superadmin };
  return session;
};

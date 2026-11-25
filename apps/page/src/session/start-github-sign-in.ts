import { type GithubSignIn, OFFICE_AUTH_ROUTE } from "@example-org/office-api";

import { GITHUB_STATE_KEY } from "./const";
import { describeAuthFailure } from "./describe-auth-failure";
import { postOfficeAuth } from "./post-office-auth";

export const startGithubSignIn = async () => {
  const response = await postOfficeAuth(OFFICE_AUTH_ROUTE.githubSignIns, {});
  if (!response.ok) {
    throw new Error(describeAuthFailure(response.status, "GitHub sign-in could not be started."));
  }

  const { url, state }: GithubSignIn = await response.json();
  sessionStorage.setItem(GITHUB_STATE_KEY, state);
  window.location.assign(url);
};

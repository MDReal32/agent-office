import { GITHUB_AUTHORIZE_URL } from "../const";
import type { GithubAuthorizeRequest } from "../types/github-authorize-request";

export const buildGithubAuthorizeUrl = (request: GithubAuthorizeRequest) => {
  const url = new URL(GITHUB_AUTHORIZE_URL);
  url.searchParams.set("client_id", request.clientId);
  url.searchParams.set("redirect_uri", request.redirectUri);
  url.searchParams.set("state", request.state);
  url.searchParams.set("code_challenge", request.codeChallenge);
  url.searchParams.set("code_challenge_method", "S256");
  return url.href;
};

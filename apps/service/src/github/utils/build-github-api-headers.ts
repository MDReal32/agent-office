import { GITHUB_API_VERSION, GITHUB_USER_AGENT } from "../const";

export const buildGithubApiHeaders = (accessToken: string) => ({
  Accept: "application/vnd.github+json",
  Authorization: `Bearer ${accessToken}`,
  "User-Agent": GITHUB_USER_AGENT,
  "X-GitHub-Api-Version": GITHUB_API_VERSION
});

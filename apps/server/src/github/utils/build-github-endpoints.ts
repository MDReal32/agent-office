import {
  ENTERPRISE_API_PATH,
  GITHUB_ACCESS_TOKEN_PATH,
  GITHUB_AUTHORIZE_PATH,
  GITHUB_COM_API_URL,
  GITHUB_COM_HOST
} from "../const";
import type { GithubEndpoints } from "../types/github-endpoints";

export const buildGithubEndpoints = (host: string): GithubEndpoints => {
  const webUrl = `https://${host}`;

  return {
    authorizeUrl: `${webUrl}${GITHUB_AUTHORIZE_PATH}`,
    accessTokenUrl: `${webUrl}${GITHUB_ACCESS_TOKEN_PATH}`,
    apiUrl: host === GITHUB_COM_HOST ? GITHUB_COM_API_URL : `${webUrl}${ENTERPRISE_API_PATH}`
  };
};

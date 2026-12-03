import { HttpStatus, Injectable } from "@nestjs/common";

import { ACTIVE_MEMBERSHIP_STATE, GITHUB_ACCESS_TOKEN_URL, GITHUB_API_URL, GITHUB_USER_AGENT } from "./const";
import { githubAccessTokenResponseSchema } from "./schema/github-access-token-response.schema";
import { githubOrgMembershipSchema } from "./schema/github-org-membership.schema";
import { githubUserSchema } from "./schema/github-user.schema";
import type { GithubCodeExchange } from "./types/github-code-exchange";
import { buildGithubApiHeaders } from "./utils/build-github-api-headers";
import { fetchGithub } from "./utils/fetch-github";
import { readGithubJson } from "./utils/read-github-json";

@Injectable()
export class GithubService {
  /**
   * Answers null when GitHub refuses the code, such as one already used, expired or issued for
   * another redirect URI or code verifier.
   */
  async exchangeCode(exchange: GithubCodeExchange) {
    const response = await fetchGithub(GITHUB_ACCESS_TOKEN_URL, {
      method: "POST",
      headers: {
        Accept: "application/json",
        "Content-Type": "application/json",
        "User-Agent": GITHUB_USER_AGENT
      },
      body: JSON.stringify({
        client_id: exchange.clientId,
        client_secret: exchange.clientSecret,
        code: exchange.code,
        redirect_uri: exchange.redirectUri,
        code_verifier: exchange.codeVerifier
      })
    });
    const result = await readGithubJson(response, githubAccessTokenResponseSchema);

    return "access_token" in result ? result.access_token : null;
  }

  async findUser(accessToken: string) {
    const response = await fetchGithub(`${GITHUB_API_URL}/user`, { headers: buildGithubApiHeaders(accessToken) });
    return readGithubJson(response, githubUserSchema);
  }

  /**
   * GitHub answers 404 for someone outside the organization. Reading another member's membership
   * needs the GitHub App's "Members" organization permission, read-only, and the App installed on
   * the organization.
   */
  async isActiveOrgMember(accessToken: string, org: string) {
    const response = await fetchGithub(`${GITHUB_API_URL}/user/memberships/orgs/${encodeURIComponent(org)}`, {
      headers: buildGithubApiHeaders(accessToken)
    });
    if (response.status === HttpStatus.NOT_FOUND) {
      return false;
    }

    const membership = await readGithubJson(response, githubOrgMembershipSchema);
    return membership.state === ACTIVE_MEMBERSHIP_STATE;
  }
}

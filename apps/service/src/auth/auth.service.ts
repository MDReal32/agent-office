import { FOUNDER_DESK_PREFIX } from "@agent-office/api";
import { Inject, Injectable } from "@nestjs/common";

import { ROOT_FOUNDER_DESK_ID } from "../floor-plan/const";
import { GithubService } from "../github/github.service";
import { buildGithubAuthorizeUrl } from "../github/utils/build-github-authorize-url";
import { OFFICE_CONFIG } from "../workspace/const";
import type { OfficeConfig } from "../workspace/types/office-config";
import { AccessTokensService } from "./access-tokens.service";
import type { GithubTokenDto } from "./dto/github-token.dto";
import type { PasswordSignInDto } from "./dto/password-sign-in.dto";
import { GithubAccountRefusedException } from "./exceptions/github-account-refused.exception";
import { GithubSignInNotConfiguredException } from "./exceptions/github-sign-in-not-configured.exception";
import { InvalidCredentialsException } from "./exceptions/invalid-credentials.exception";
import { InvalidGithubSignInException } from "./exceptions/invalid-github-sign-in.exception";
import { GithubSignInsService } from "./github-sign-ins.service";
import { buildCodeChallenge } from "./utils/build-code-challenge";
import { findGithubApp } from "./utils/find-github-app";
import { matchesRootCredentials } from "./utils/matches-root-credentials";

@Injectable()
export class AuthService {
  constructor(
    private readonly accessTokens: AccessTokensService,
    private readonly githubSignIns: GithubSignInsService,
    private readonly github: GithubService,
    @Inject(OFFICE_CONFIG) private readonly config: Pick<OfficeConfig, "signIn">
  ) {}

  /**
   * Only the root account signs in with a password; everyone else signs in with GitHub.
   */
  signInWithPassword(dto: PasswordSignInDto) {
    if (!matchesRootCredentials(dto)) {
      throw new InvalidCredentialsException();
    }

    return this.accessTokens.issue(ROOT_FOUNDER_DESK_ID);
  }

  /**
   * The code verifier stays on the server: only its challenge goes to GitHub, and the page gets back
   * the state alone, to check against the one GitHub returns.
   */
  startGithubSignIn() {
    const app = this.findGithubApp();
    const { state, codeVerifier } = this.githubSignIns.open();
    const url = buildGithubAuthorizeUrl({
      clientId: app.clientId,
      redirectUri: app.redirectUri,
      state,
      codeChallenge: buildCodeChallenge(codeVerifier)
    });

    return { url, state };
  }

  /**
   * The GitHub access token is used for these reads only and never stored: the founder's membership
   * of the organization, then their login, which names their desk.
   */
  async finishGithubSignIn(dto: GithubTokenDto) {
    const app = this.findGithubApp();
    const codeVerifier = this.githubSignIns.consume(dto.state);
    if (!codeVerifier) {
      throw new InvalidGithubSignInException();
    }

    const githubAccessToken = await this.github.exchangeCode({
      clientId: app.clientId,
      clientSecret: app.clientSecret,
      redirectUri: app.redirectUri,
      code: dto.code,
      codeVerifier
    });
    if (!githubAccessToken) {
      throw new InvalidGithubSignInException();
    }

    const isMember = await this.github.isActiveOrgMember(githubAccessToken, app.githubOrg);
    if (!isMember) {
      throw new GithubAccountRefusedException();
    }

    const { login } = await this.github.findUser(githubAccessToken);
    return this.accessTokens.issue(`${FOUNDER_DESK_PREFIX}${login}`);
  }

  private findGithubApp() {
    const app = findGithubApp(this.config.signIn.githubOrg);
    if (!app) {
      throw new GithubSignInNotConfiguredException();
    }

    return app;
  }
}

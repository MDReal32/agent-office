import { FOUNDER_DESK_PREFIX } from "@agent-office/api";
import { Inject, Injectable } from "@nestjs/common";

import { GithubService } from "../github/github.service";
import { OFFICE_SETTINGS } from "../settings/const";
import type { OfficeSettings } from "../settings/types/office-settings";
import { OFFICE_CONFIG } from "../workspace/const";
import type { OfficeConfig } from "../workspace/types/office-config";
import { AccessTokensService } from "./access-tokens.service";
import type { GithubTokenDto } from "./dto/github-token.dto";
import { GithubAccountRefusedException } from "./exceptions/github-account-refused.exception";
import { GithubSignInNotConfiguredException } from "./exceptions/github-sign-in-not-configured.exception";
import { InvalidGithubSignInException } from "./exceptions/invalid-github-sign-in.exception";
import { GithubSignInsService } from "./github-sign-ins.service";
import { SuperadminService } from "./superadmin.service";
import { buildCodeChallenge } from "./utils/build-code-challenge";
import { findGithubApp } from "./utils/find-github-app";

@Injectable()
export class AuthService {
  constructor(
    private readonly accessTokens: AccessTokensService,
    private readonly githubSignIns: GithubSignInsService,
    private readonly github: GithubService,
    private readonly superadmin: SuperadminService,
    @Inject(OFFICE_CONFIG) private readonly config: Pick<OfficeConfig, "signIn">,
    @Inject(OFFICE_SETTINGS) private readonly settings: OfficeSettings
  ) {}

  /**
   * The code verifier stays on the server: only its challenge goes to GitHub, and the page gets back
   * the state alone, to check against the one GitHub returns.
   */
  startGithubSignIn() {
    const app = this.findGithubApp();
    const { state, codeVerifier } = this.githubSignIns.open();
    const url = this.github.buildAuthorizeUrl({
      clientId: app.clientId,
      redirectUri: app.redirectUri,
      state,
      codeChallenge: buildCodeChallenge(codeVerifier)
    });

    return { url, state };
  }

  /**
   * The GitHub access token is used for these reads only and never stored: the founder's membership
   * of the organization, then their login, which names their desk. The first person ever to sign in
   * becomes the office's superadmin.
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
    const superadmin = this.superadmin.claim(login);
    return this.accessTokens.issue(`${FOUNDER_DESK_PREFIX}${login}`, superadmin);
  }

  private findGithubApp() {
    const app = findGithubApp(this.config.signIn.githubOrg, this.settings);
    if (!app) {
      throw new GithubSignInNotConfiguredException();
    }

    return app;
  }
}

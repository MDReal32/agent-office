import { Injectable, type NestMiddleware } from "@nestjs/common";
import type { NextFunction, Response } from "express";

import { AccessTokensService } from "../auth/access-tokens.service";
import { SignInRequiredException } from "./exceptions/sign-in-required.exception";
import type { FounderRequest } from "./types/founder-request";
import { readBearerToken } from "./utils/read-bearer-token";

/**
 * The office starts agents that can read the repository and, once approvals arrive, change it, so
 * every route but sign-in and the hooks' activity needs an office access token. The founder the
 * token was issued to is kept on the request, for `CurrentFounderDeskId`.
 */
@Injectable()
export class OfficeAccessMiddleware implements NestMiddleware {
  constructor(private readonly accessTokens: AccessTokensService) {}

  use(request: FounderRequest, _response: Response, next: NextFunction) {
    const accessToken = readBearerToken(request.headers.authorization);
    const founderDeskId = accessToken ? this.accessTokens.findFounderDeskId(accessToken) : null;
    if (!founderDeskId) {
      throw new SignInRequiredException();
    }

    request.founderDeskId = founderDeskId;
    next();
  }
}

import { Injectable, type NestMiddleware } from "@nestjs/common";
import type { NextFunction, Request, Response } from "express";

import { AccessTokensService } from "../auth/access-tokens.service";
import { SignInRequiredException } from "./exceptions/sign-in-required.exception";
import { readBearerToken } from "./utils/read-bearer-token";

/**
 * The office starts agents that can read the repository and, once approvals arrive, change it, so
 * every route but sign-in and the hooks' activity needs an office access token.
 */
@Injectable()
export class OfficeAccessMiddleware implements NestMiddleware {
  constructor(private readonly accessTokens: AccessTokensService) {}

  use(request: Request, _response: Response, next: NextFunction) {
    const accessToken = readBearerToken(request.headers.authorization);
    if (!accessToken || !this.accessTokens.isValid(accessToken)) {
      throw new SignInRequiredException();
    }

    next();
  }
}

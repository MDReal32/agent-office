import { Injectable, type NestMiddleware } from "@nestjs/common";
import type { NextFunction, Request, Response } from "express";

import { env } from "../env";
import { ForeignHostException } from "./exceptions/foreign-host.exception";
import { InvalidOfficeTokenException } from "./exceptions/invalid-office-token.exception";
import { isLoopbackHostname } from "./utils/is-loopback-hostname";
import { isMatchingToken } from "./utils/is-matching-token";
import { readBearerToken } from "./utils/read-bearer-token";
import { readHostname } from "./utils/read-hostname";

/**
 * The office starts agents that can read the repository and, once approvals arrive, change it. The
 * host check stops a web page that rebinds its own domain to 127.0.0.1 from reaching the office,
 * and the token stops any page the founder visits from sending PM a prompt.
 */
@Injectable()
export class OfficeAccessMiddleware implements NestMiddleware {
  use(request: Request, _response: Response, next: NextFunction) {
    const hostname = readHostname(request.headers.host);
    if (!hostname || !isLoopbackHostname(hostname)) {
      throw new ForeignHostException();
    }

    const token = readBearerToken(request.headers.authorization);
    if (!token || !isMatchingToken(token, env.OFFICE_API_TOKEN)) {
      throw new InvalidOfficeTokenException();
    }

    next();
  }
}

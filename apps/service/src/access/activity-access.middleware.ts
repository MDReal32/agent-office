import { Injectable, type NestMiddleware } from "@nestjs/common";
import type { NextFunction, Request, Response } from "express";

import { ActivityNotJsonException } from "./exceptions/activity-not-json.exception";
import { BrowserRequestException } from "./exceptions/browser-request.exception";
import { ForeignHostException } from "./exceptions/foreign-host.exception";
import { isLoopbackHostname } from "./utils/is-loopback-hostname";
import { readHostname } from "./utils/read-hostname";

/**
 * Claude Code's hooks report activity from this machine with no admin sign-in, so this route stays
 * out of a web page's reach instead: a loopback host stops DNS rebinding, a browser always sends an
 * `Origin` with a cross-site post and Claude Code never does, and a JSON body is one a page cannot
 * post across sites without a CORS preflight, which the office never answers. Activity only moves
 * desks on the page, so the worst a local process could do through it is draw work that did not
 * happen.
 */
@Injectable()
export class ActivityAccessMiddleware implements NestMiddleware {
  use(request: Request, _response: Response, next: NextFunction) {
    const hostname = readHostname(request.headers.host);
    if (!hostname || !isLoopbackHostname(hostname)) {
      throw new ForeignHostException();
    }
    if (request.headers.origin !== undefined) {
      throw new BrowserRequestException();
    }
    if (!request.is("application/json")) {
      throw new ActivityNotJsonException();
    }

    next();
  }
}

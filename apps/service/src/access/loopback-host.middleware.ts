import { Injectable, type NestMiddleware } from "@nestjs/common";
import type { NextFunction, Request, Response } from "express";

import { ForeignHostException } from "./exceptions/foreign-host.exception";
import { isLoopbackHostname } from "./utils/is-loopback-hostname";
import { readHostname } from "./utils/read-hostname";

/**
 * Stops a web page that rebinds its own domain to 127.0.0.1 from reaching the office, sign-in
 * routes included.
 */
@Injectable()
export class LoopbackHostMiddleware implements NestMiddleware {
  use(request: Request, _response: Response, next: NextFunction) {
    const hostname = readHostname(request.headers.host);
    if (!hostname || !isLoopbackHostname(hostname)) {
      throw new ForeignHostException();
    }

    next();
  }
}

import { HttpStatus } from "@nestjs/common";
import type { NextFunction, Request, Response } from "express";

import { ForeignHostException } from "../access/exceptions/foreign-host.exception";
import { isLoopbackHostname } from "../access/utils/is-loopback-hostname";
import { readHostname } from "../access/utils/read-hostname";
import { isPageRequest } from "./utils/is-page-request";

/**
 * The page's files need no sign-in, but they answer only a loopback host, like the API, so a site
 * that rebinds its own domain to this machine can't load them.
 */
export const rejectForeignPageHost = (request: Request, response: Response, next: NextFunction) => {
  if (!isPageRequest(request)) {
    next();
    return;
  }

  const hostname = readHostname(request.headers.host);
  if (!hostname || !isLoopbackHostname(hostname)) {
    response.status(HttpStatus.FORBIDDEN).json(new ForeignHostException().getResponse());
    return;
  }

  next();
};

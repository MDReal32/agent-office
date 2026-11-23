import { Injectable, type NestMiddleware } from "@nestjs/common";
import type { NextFunction, Request, Response } from "express";

import { AdminPanelAccessService } from "./admin-panel-access.service";
import { AdminSignInRequiredException } from "./exceptions/admin-sign-in-required.exception";
import { ForeignHostException } from "./exceptions/foreign-host.exception";
import { isLoopbackHostname } from "./utils/is-loopback-hostname";
import { readBearerToken } from "./utils/read-bearer-token";
import { readHostname } from "./utils/read-hostname";

/**
 * The office starts agents that can read the repository and, once approvals arrive, change it. The
 * host check stops a web page that rebinds its own domain to 127.0.0.1 from reaching the office,
 * and the admin sign-in stops anyone without the `office.use` permission from sending PM a prompt.
 */
@Injectable()
export class OfficeAccessMiddleware implements NestMiddleware {
  constructor(private readonly adminPanelAccess: AdminPanelAccessService) {}

  async use(request: Request, _response: Response, next: NextFunction) {
    const hostname = readHostname(request.headers.host);
    if (!hostname || !isLoopbackHostname(hostname)) {
      throw new ForeignHostException();
    }

    const accessToken = readBearerToken(request.headers.authorization);
    if (!accessToken) {
      throw new AdminSignInRequiredException();
    }

    await this.adminPanelAccess.assertOfficeAccess(accessToken);
    next();
  }
}

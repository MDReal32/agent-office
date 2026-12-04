import { FOUNDER_DESK_PREFIX } from "@agent-office/api";
import { type CanActivate, type ExecutionContext, Injectable } from "@nestjs/common";

import { SuperadminService } from "../auth/superadmin.service";
import { SuperadminRequiredException } from "./exceptions/superadmin-required.exception";
import type { FounderRequest } from "./types/founder-request";

/**
 * Lets through only the superadmin, whose founder desk is named after their GitHub login.
 * `OfficeAccessMiddleware` has already put the signed-in founder's desk on the request.
 */
@Injectable()
export class SuperadminGuard implements CanActivate {
  constructor(private readonly superadmin: SuperadminService) {}

  canActivate(context: ExecutionContext) {
    const { founderDeskId } = context.switchToHttp().getRequest<FounderRequest>();
    const login = this.superadmin.find();
    const superadminDeskId = login ? `${FOUNDER_DESK_PREFIX}${login}`.toLowerCase() : null;
    if (!superadminDeskId || founderDeskId?.toLowerCase() !== superadminDeskId) {
      throw new SuperadminRequiredException();
    }

    return true;
  }
}

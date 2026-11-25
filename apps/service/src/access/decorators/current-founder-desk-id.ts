import { createParamDecorator, type ExecutionContext } from "@nestjs/common";

import { SignInRequiredException } from "../exceptions/sign-in-required.exception";
import type { FounderRequest } from "../types/founder-request";

/**
 * `OfficeAccessMiddleware` reads the founder's desk from their access token and stores it on the
 * request, so this works on every route but sign-in and the hooks' activity.
 */
export const CurrentFounderDeskId = createParamDecorator((_data: unknown, context: ExecutionContext) => {
  const { founderDeskId } = context.switchToHttp().getRequest<FounderRequest>();
  if (!founderDeskId) {
    throw new SignInRequiredException();
  }

  return founderDeskId;
});

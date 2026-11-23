import { HttpStatus } from "@nestjs/common";

const STATUS_BY_AUTHORIZATION: Record<string, number> = {
  "Bearer founder-token": HttpStatus.NO_CONTENT,
  "Bearer support-token": HttpStatus.FORBIDDEN
};

/**
 * Stands in for the admin panel's office access check in the e2e tests. A founder may enter, a
 * support admin lacks `office.use`, `unreachable-token` acts as if the admin panel were down, and
 * any other token is refused.
 */
export const answerAsAdminPanel = async (_url: URL | RequestInfo, init?: RequestInit) => {
  const authorization = new Headers(init?.headers).get("authorization") ?? "";
  if (authorization === "Bearer unreachable-token") {
    throw new TypeError("fetch failed");
  }

  return new Response(null, { status: STATUS_BY_AUTHORIZATION[authorization] ?? HttpStatus.UNAUTHORIZED });
};

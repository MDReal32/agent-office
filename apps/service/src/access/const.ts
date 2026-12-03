export const BEARER_TOKEN_PATTERN = /^Bearer\s+(\S+)$/i;

/**
 * Every route, the root included, so a route added later is never left open by mistake.
 */
export const OFFICE_ACCESS_ROUTE = "{*path}";

export const AUTH_ROUTE = "auth/{*path}";

export const LOOPBACK_HOSTNAMES = ["localhost", "127.0.0.1", "[::1]"];

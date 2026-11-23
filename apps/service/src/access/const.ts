export const BEARER_TOKEN_PATTERN = /^Bearer\s+(\S+)$/i;

/**
 * Every route, the root included, so a route added later is never left open by mistake.
 */
export const OFFICE_ACCESS_ROUTE = "{*path}";

export const LOOPBACK_HOSTNAMES = ["localhost", "127.0.0.1", "[::1]"];

export const ADMIN_OFFICE_ACCESS_PATH = "/api/admin-panel/v1/office-access";

/**
 * The page connects to the event stream through this check, so a hung admin panel must fail the
 * request quickly rather than hold the connection open.
 */
export const ADMIN_ACCESS_CHECK_TIMEOUT_MS = 5000;

import { ADMIN_AUTH_PATH } from "./const";
import type { AdminAuthRequest } from "./types/admin-auth-request";
import type { AdminSession } from "./types/admin-session";
import type { AdminTokenResponse } from "./types/admin-token-response";

/**
 * Resolves to null when the admin panel answers 401, which it gives for a wrong email or password
 * and for a refresh token it no longer accepts, without saying which.
 */
export const postAdminAuth = async ({ route, body }: AdminAuthRequest) => {
  const response = await fetch(`${ADMIN_AUTH_PATH}/${route}`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(body)
  });
  if (response.status === 401) {
    return null;
  }
  if (!response.ok) {
    throw new Error(`The admin panel answered ${response.status} ${response.statusText} to ${route}.`);
  }

  const { accessToken, refreshToken }: AdminTokenResponse = await response.json();
  const session: AdminSession = { accessToken, refreshToken };
  return session;
};

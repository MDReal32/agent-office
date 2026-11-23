import type { AdminSession } from "./admin-session";

/**
 * What the admin panel API answers to `auth/token` and `auth/refresh-token`.
 */
export interface AdminTokenResponse extends AdminSession {
  expiresIn: number;
  tokenType: string;
}

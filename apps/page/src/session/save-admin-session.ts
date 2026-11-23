import { ADMIN_SESSION_KEY } from "./const";
import type { AdminSession } from "./types/admin-session";

/**
 * Keeps the session for this tab only, so it is gone when the tab closes.
 */
export const saveAdminSession = (session: AdminSession) =>
  sessionStorage.setItem(ADMIN_SESSION_KEY, JSON.stringify(session));

import { ADMIN_SESSION_KEY } from "./const";
import { isAdminSession } from "./is-admin-session";

/**
 * A stored value of another shape, such as one an older page wrote, counts as no session, so the
 * founder is asked to sign in again.
 */
export const readAdminSession = () => {
  const stored = sessionStorage.getItem(ADMIN_SESSION_KEY);
  if (!stored) {
    return null;
  }

  const session: unknown = JSON.parse(stored);
  return isAdminSession(session) ? session : null;
};

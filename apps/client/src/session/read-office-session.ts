import { SESSION_KEY } from "./const";
import { isOfficeSession } from "./is-office-session";

/**
 * A stored value of another shape, such as one an older page wrote, counts as no session, so the
 * founder is asked to sign in again.
 */
export const readOfficeSession = () => {
  const stored = sessionStorage.getItem(SESSION_KEY);
  if (!stored) {
    return null;
  }

  const session: unknown = JSON.parse(stored);
  return isOfficeSession(session) ? session : null;
};

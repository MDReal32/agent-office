import { SESSION_KEY } from "./const";
import type { StoredSession } from "./types/stored-session";

/**
 * Keeps the session for this tab only, so it is gone when the tab closes.
 */
export const saveOfficeSession = (session: StoredSession) =>
  sessionStorage.setItem(SESSION_KEY, JSON.stringify(session));

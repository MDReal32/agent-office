import { SESSION_KEY } from "./const";
import { readOfficeSession } from "./read-office-session";

/**
 * Forgets the session with this token. A newer one, which another tab signed in with since, stays.
 */
export const clearOfficeSession = (accessToken: string) => {
  if (readOfficeSession()?.accessToken === accessToken) {
    localStorage.removeItem(SESSION_KEY);
  }
};

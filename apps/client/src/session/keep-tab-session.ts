import { SESSION_KEY } from "./const";

/**
 * Moves a session that an older page kept for its tab alone to where every tab finds it, unless one is
 * there already.
 */
// TODO: remove once nobody has a tab open from before sessions were shared, which is 12 hours at most.
export const keepTabSession = () => {
  const stored = sessionStorage.getItem(SESSION_KEY);
  if (!stored) {
    return;
  }

  sessionStorage.removeItem(SESSION_KEY);
  if (!localStorage.getItem(SESSION_KEY)) {
    localStorage.setItem(SESSION_KEY, stored);
  }
};

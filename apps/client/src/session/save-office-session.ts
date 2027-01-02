import { SESSION_KEY } from "./const";
import type { StoredSession } from "./types/stored-session";

/**
 * Keeps the session for the whole browser: every tab shares it, and closing one, or a phone that puts it
 * away, signs nobody out.
 */
export const saveOfficeSession = (session: StoredSession) => localStorage.setItem(SESSION_KEY, JSON.stringify(session));

import { clearOfficeSession } from "./clear-office-session";
import type { StoredSession } from "./types/stored-session";

/**
 * Holds the browser's office session. The office keeps no refresh token, so a session that the office
 * refuses is over and the keeper only ends it.
 */
export class OfficeSessionKeeper {
  constructor(
    private readonly session: StoredSession,
    private readonly onEnded: (reason: string | null) => void
  ) {}

  get accessToken() {
    return this.session.accessToken;
  }

  get superadmin() {
    return this.session.superadmin ?? false;
  }

  end(reason: string | null) {
    clearOfficeSession(this.session.accessToken);
    this.onEnded(reason);
  }
}

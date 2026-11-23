import { clearAdminSession } from "./clear-admin-session";
import { SESSION_EXPIRED_MESSAGE } from "./const";
import { postAdminAuth } from "./post-admin-auth";
import { saveAdminSession } from "./save-admin-session";
import { SignedOutError } from "./signed-out-error";
import type { AdminSession } from "./types/admin-session";

/**
 * Holds the tab's admin session. The admin panel rotates refresh tokens and ends the whole sign-in
 * when one is used twice, so every request that meets an expired access token waits on one shared
 * renewal instead of starting its own.
 */
export class AdminSessionKeeper {
  private renewal: Promise<void> | null = null;

  constructor(
    private session: AdminSession,
    private readonly onEnded: (reason: string | null) => void
  ) {}

  get accessToken() {
    return this.session.accessToken;
  }

  async renew(expiredAccessToken: string) {
    if (this.session.accessToken !== expiredAccessToken) {
      return;
    }

    this.renewal ??= this.refresh().finally(() => {
      this.renewal = null;
    });
    await this.renewal;
  }

  end(reason: string | null) {
    clearAdminSession();
    this.onEnded(reason);
  }

  private async refresh() {
    const renewed = await postAdminAuth({ route: "refresh-token", body: { refreshToken: this.session.refreshToken } });
    if (!renewed) {
      this.end(SESSION_EXPIRED_MESSAGE);
      throw new SignedOutError(SESSION_EXPIRED_MESSAGE);
    }

    this.session = renewed;
    saveAdminSession(renewed);
  }
}

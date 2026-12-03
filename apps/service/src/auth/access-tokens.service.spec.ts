import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { openTestDatabase } from "../database/testing/open-test-database";
import { AccessTokensService } from "./access-tokens.service";
import { ACCESS_TOKEN_TTL_MS } from "./const";

describe("AccessTokensService", () => {
  beforeEach(() => {
    vi.useFakeTimers();
  });

  afterEach(() => {
    vi.useRealTimers();
  });

  it("knows whose a token it issued is until it expires", () => {
    const service = new AccessTokensService(openTestDatabase());
    const { accessToken, expiresIn } = service.issue("founder-octocat", false);

    expect(expiresIn).toBe(ACCESS_TOKEN_TTL_MS / 1000);
    expect(service.findFounderDeskId(accessToken)).toBe("founder-octocat");

    vi.advanceTimersByTime(ACCESS_TOKEN_TTL_MS);
    expect(service.findFounderDeskId(accessToken)).toBeNull();
  });

  it("keeps a token across a restart, and refuses one another office issued", () => {
    const database = openTestDatabase();
    const { accessToken } = new AccessTokensService(database).issue("founder-octocat", false);
    const elsewhere = new AccessTokensService(openTestDatabase()).issue("founder-octocat", false);

    const restarted = new AccessTokensService(database);

    expect(restarted.findFounderDeskId(accessToken)).toBe("founder-octocat");
    expect(restarted.findFounderDeskId(elsewhere.accessToken)).toBeNull();
    expect(restarted.findFounderDeskId("forged-token")).toBeNull();
  });

  it("keeps each founder's tokens apart, and forgets expired ones when it issues another", () => {
    const database = openTestDatabase();
    const service = new AccessTokensService(database);
    const superadmin = service.issue("founder-hubot", true);
    const member = service.issue("founder-octocat", false);

    expect(service.findFounderDeskId(superadmin.accessToken)).toBe("founder-hubot");
    expect(service.findFounderDeskId(member.accessToken)).toBe("founder-octocat");

    vi.advanceTimersByTime(ACCESS_TOKEN_TTL_MS);
    service.issue("founder-octocat", false);
    expect(database.prepare("SELECT COUNT(*) AS count FROM access_tokens").get()).toEqual({ count: 1 });
  });
});

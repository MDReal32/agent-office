import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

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
    const service = new AccessTokensService();
    const { accessToken, expiresIn } = service.issue("founder-octocat", false);

    expect(expiresIn).toBe(ACCESS_TOKEN_TTL_MS / 1000);
    expect(service.findFounderDeskId(accessToken)).toBe("founder-octocat");

    vi.advanceTimersByTime(ACCESS_TOKEN_TTL_MS);
    expect(service.findFounderDeskId(accessToken)).toBeNull();
  });

  it("refuses a token it never issued, and one another instance issued", () => {
    const service = new AccessTokensService();
    const { accessToken } = new AccessTokensService().issue("founder-octocat", false);

    expect(service.findFounderDeskId("forged-token")).toBeNull();
    expect(service.findFounderDeskId(accessToken)).toBeNull();
  });

  it("keeps each founder's tokens apart", () => {
    const service = new AccessTokensService();
    const superadmin = service.issue("founder-hubot", true);
    const member = service.issue("founder-octocat", false);

    expect(service.findFounderDeskId(superadmin.accessToken)).toBe("founder-hubot");
    expect(service.findFounderDeskId(member.accessToken)).toBe("founder-octocat");
  });
});

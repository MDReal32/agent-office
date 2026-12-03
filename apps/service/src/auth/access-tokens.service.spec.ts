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
    const { accessToken, expiresIn } = service.issue("founder-root");

    expect(expiresIn).toBe(ACCESS_TOKEN_TTL_MS / 1000);
    expect(service.findFounderDeskId(accessToken)).toBe("founder-root");

    vi.advanceTimersByTime(ACCESS_TOKEN_TTL_MS);
    expect(service.findFounderDeskId(accessToken)).toBeNull();
  });

  it("refuses a token it never issued, and one another instance issued", () => {
    const service = new AccessTokensService();
    const { accessToken } = new AccessTokensService().issue("founder-root");

    expect(service.findFounderDeskId("forged-token")).toBeNull();
    expect(service.findFounderDeskId(accessToken)).toBeNull();
  });

  it("keeps each founder's tokens apart", () => {
    const service = new AccessTokensService();
    const root = service.issue("founder-root");
    const member = service.issue("founder-octocat");

    expect(service.findFounderDeskId(root.accessToken)).toBe("founder-root");
    expect(service.findFounderDeskId(member.accessToken)).toBe("founder-octocat");
  });
});

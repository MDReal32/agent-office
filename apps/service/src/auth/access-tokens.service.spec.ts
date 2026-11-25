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

  it("accepts a token it issued until it expires", () => {
    const service = new AccessTokensService();
    const { accessToken, expiresIn } = service.issue();

    expect(expiresIn).toBe(ACCESS_TOKEN_TTL_MS / 1000);
    expect(service.isValid(accessToken)).toBe(true);

    vi.advanceTimersByTime(ACCESS_TOKEN_TTL_MS);
    expect(service.isValid(accessToken)).toBe(false);
  });

  it("refuses a token it never issued, and one another instance issued", () => {
    const service = new AccessTokensService();
    const { accessToken } = new AccessTokensService().issue();

    expect(service.isValid("forged-token")).toBe(false);
    expect(service.isValid(accessToken)).toBe(false);
  });
});

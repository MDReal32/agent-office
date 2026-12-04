import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { GITHUB_SIGN_IN_TTL_MS } from "./const";
import { GithubSignInsService } from "./github-sign-ins.service";

describe("GithubSignInsService", () => {
  beforeEach(() => {
    vi.useFakeTimers();
  });

  afterEach(() => {
    vi.useRealTimers();
  });

  it("hands back a state's code verifier once", () => {
    const service = new GithubSignInsService();
    const { state, codeVerifier } = service.open();

    expect(service.consume(state)).toBe(codeVerifier);
    expect(service.consume(state)).toBeNull();
  });

  it("forgets a state after ten minutes", () => {
    const service = new GithubSignInsService();
    const { state } = service.open();

    vi.advanceTimersByTime(GITHUB_SIGN_IN_TTL_MS);

    expect(service.consume(state)).toBeNull();
  });
});

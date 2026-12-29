import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { SESSION_KEY } from "./const";
import { OfficeSessionKeeper } from "./session-keeper";

describe("OfficeSessionKeeper", () => {
  const stored = new Map<string, string>();
  const onEnded = vi.fn();

  beforeEach(() => {
    stored.clear();
    onEnded.mockReset();
    vi.stubGlobal("sessionStorage", { getItem: () => null });
    vi.stubGlobal("localStorage", {
      getItem: (key: string) => stored.get(key) ?? null,
      setItem: (key: string, value: string) => stored.set(key, value),
      removeItem: (key: string) => stored.delete(key)
    });
  });

  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it("gives the access token of the session it holds", () => {
    const keeper = new OfficeSessionKeeper({ accessToken: "access-1" }, onEnded);

    expect(keeper.accessToken).toBe("access-1");
  });

  it("ends the session by clearing the stored one and telling its owner why", () => {
    stored.set(SESSION_KEY, JSON.stringify({ accessToken: "access-1" }));
    const keeper = new OfficeSessionKeeper({ accessToken: "access-1" }, onEnded);

    keeper.end("Your sign-in has ended. Sign in again.");

    expect(onEnded).toHaveBeenCalledExactlyOnceWith("Your sign-in has ended. Sign in again.");
    expect(stored.has(SESSION_KEY)).toBe(false);
  });

  it("leaves a newer session of another tab alone", () => {
    const newer = JSON.stringify({ accessToken: "access-2" });
    stored.set(SESSION_KEY, newer);

    new OfficeSessionKeeper({ accessToken: "access-1" }, onEnded).end("Your sign-in has ended. Sign in again.");

    expect(stored.get(SESSION_KEY)).toBe(newer);
  });
});

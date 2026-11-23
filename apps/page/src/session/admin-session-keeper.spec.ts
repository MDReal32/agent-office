import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { AdminSessionKeeper } from "./admin-session-keeper";
import { ADMIN_SESSION_KEY, SESSION_EXPIRED_MESSAGE } from "./const";
import { SignedOutError } from "./signed-out-error";

const SIGNED_IN = { accessToken: "access-1", refreshToken: "refresh-1" };
const RENEWED = { accessToken: "access-2", refreshToken: "refresh-2", expiresIn: 900, tokenType: "Bearer" };

describe("AdminSessionKeeper", () => {
  const stored = new Map<string, string>();
  const adminPanel = vi.fn<typeof fetch>();
  const onEnded = vi.fn();

  beforeEach(() => {
    stored.clear();
    adminPanel.mockReset();
    onEnded.mockReset();
    vi.stubGlobal("fetch", adminPanel);
    vi.stubGlobal("sessionStorage", {
      getItem: (key: string) => stored.get(key) ?? null,
      setItem: (key: string, value: string) => stored.set(key, value),
      removeItem: (key: string) => stored.delete(key)
    });
  });

  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it("renews once for every request that met the same expired token, and keeps the new pair", async () => {
    adminPanel.mockResolvedValue(Response.json(RENEWED));
    const keeper = new AdminSessionKeeper(SIGNED_IN, onEnded);

    await Promise.all([keeper.renew("access-1"), keeper.renew("access-1"), keeper.renew("access-1")]);

    expect(adminPanel).toHaveBeenCalledTimes(1);
    expect(JSON.parse(String(adminPanel.mock.calls[0]?.[1]?.body))).toEqual({ refreshToken: "refresh-1" });
    expect(keeper.accessToken).toBe("access-2");
    expect(JSON.parse(stored.get(ADMIN_SESSION_KEY) ?? "null")).toEqual({
      accessToken: "access-2",
      refreshToken: "refresh-2"
    });
  });

  it("does not renew again for a request that used a token already replaced", async () => {
    adminPanel.mockResolvedValue(Response.json(RENEWED));
    const keeper = new AdminSessionKeeper(SIGNED_IN, onEnded);
    await keeper.renew("access-1");

    await keeper.renew("access-1");

    expect(adminPanel).toHaveBeenCalledTimes(1);
  });

  it("ends the session when the admin panel refuses the refresh token", async () => {
    adminPanel.mockResolvedValue(new Response(null, { status: 401 }));
    stored.set(ADMIN_SESSION_KEY, JSON.stringify(SIGNED_IN));
    const keeper = new AdminSessionKeeper(SIGNED_IN, onEnded);

    await expect(keeper.renew("access-1")).rejects.toBeInstanceOf(SignedOutError);

    expect(onEnded).toHaveBeenCalledExactlyOnceWith(SESSION_EXPIRED_MESSAGE);
    expect(stored.has(ADMIN_SESSION_KEY)).toBe(false);
  });

  it("keeps the session when the admin panel cannot be reached, so the next request tries again", async () => {
    adminPanel.mockRejectedValueOnce(new TypeError("fetch failed")).mockResolvedValue(Response.json(RENEWED));
    const keeper = new AdminSessionKeeper(SIGNED_IN, onEnded);

    await expect(keeper.renew("access-1")).rejects.toThrow("fetch failed");
    await keeper.renew("access-1");

    expect(onEnded).not.toHaveBeenCalled();
    expect(keeper.accessToken).toBe("access-2");
  });
});

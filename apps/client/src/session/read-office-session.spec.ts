import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { SESSION_KEY } from "./const";
import { readOfficeSession } from "./read-office-session";
import { saveOfficeSession } from "./save-office-session";

const fakeStorage = (stored: Map<string, string>) => ({
  getItem: (key: string) => stored.get(key) ?? null,
  setItem: (key: string, value: string) => stored.set(key, value),
  removeItem: (key: string) => stored.delete(key)
});

describe("readOfficeSession", () => {
  const browser = new Map<string, string>();
  const tab = new Map<string, string>();

  beforeEach(() => {
    browser.clear();
    tab.clear();
    vi.stubGlobal("localStorage", fakeStorage(browser));
    vi.stubGlobal("sessionStorage", fakeStorage(tab));
  });

  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it("finds the session in every tab, also in one opened later", () => {
    saveOfficeSession({ accessToken: "access-1", superadmin: true });
    vi.stubGlobal("sessionStorage", fakeStorage(new Map()));

    expect(readOfficeSession()).toEqual({ accessToken: "access-1", superadmin: true });
  });

  it("takes over the session an older page kept for its tab", () => {
    tab.set(SESSION_KEY, JSON.stringify({ accessToken: "access-1" }));

    expect(readOfficeSession()).toEqual({ accessToken: "access-1" });
    expect([browser.has(SESSION_KEY), tab.has(SESSION_KEY)]).toEqual([true, false]);
  });

  it("prefers the browser's session to the tab's older one", () => {
    browser.set(SESSION_KEY, JSON.stringify({ accessToken: "access-2" }));
    tab.set(SESSION_KEY, JSON.stringify({ accessToken: "access-1" }));

    expect(readOfficeSession()).toEqual({ accessToken: "access-2" });
  });

  it("counts a value of another shape as no session", () => {
    browser.set(SESSION_KEY, JSON.stringify({ token: "access-1" }));

    expect(readOfficeSession()).toBeNull();
  });
});

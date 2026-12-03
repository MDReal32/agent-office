import { describe, expect, it } from "vitest";

import { readHostname } from "./read-hostname";

describe("readHostname", () => {
  it("drops the port", () => {
    expect(readHostname("localhost:3510")).toBe("localhost");
  });

  it("keeps an IPv6 address in brackets", () => {
    expect(readHostname("[::1]:3510")).toBe("[::1]");
  });

  it("reads a rebound domain as itself", () => {
    expect(readHostname("attacker.example:3510")).toBe("attacker.example");
  });

  it("returns null without a header", () => {
    expect(readHostname(undefined)).toBeNull();
  });

  it("returns null for a header that is no host", () => {
    expect(readHostname("a b")).toBeNull();
  });
});

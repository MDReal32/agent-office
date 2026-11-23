import { describe, expect, it } from "vitest";

import { isLoopbackHostname } from "./is-loopback-hostname";

describe("isLoopbackHostname", () => {
  it.each(["localhost", "127.0.0.1", "[::1]"])("accepts %s", hostname => {
    expect(isLoopbackHostname(hostname)).toBe(true);
  });

  it.each(["0.0.0.0", "192.168.1.10", "localhost.example", "attacker.example"])("rejects %s", hostname => {
    expect(isLoopbackHostname(hostname)).toBe(false);
  });
});

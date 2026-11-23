import { describe, expect, it } from "vitest";

import { readBearerToken } from "./read-bearer-token";

describe("readBearerToken", () => {
  it("reads the token after the scheme", () => {
    expect(readBearerToken("Bearer abc123")).toBe("abc123");
  });

  it("accepts the scheme in any case", () => {
    expect(readBearerToken("bearer abc123")).toBe("abc123");
  });

  it("returns null for another scheme", () => {
    expect(readBearerToken("Basic abc123")).toBeNull();
  });

  it("returns null without a header", () => {
    expect(readBearerToken(undefined)).toBeNull();
  });
});

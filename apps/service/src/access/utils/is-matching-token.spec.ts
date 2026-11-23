import { describe, expect, it } from "vitest";

import { isMatchingToken } from "./is-matching-token";

describe("isMatchingToken", () => {
  it("accepts the same token", () => {
    expect(isMatchingToken("a".repeat(40), "a".repeat(40))).toBe(true);
  });

  it("rejects a different token of the same length", () => {
    expect(isMatchingToken("a".repeat(40), "b".repeat(40))).toBe(false);
  });

  it("rejects a prefix of the token", () => {
    expect(isMatchingToken("a".repeat(20), "a".repeat(40))).toBe(false);
  });
});

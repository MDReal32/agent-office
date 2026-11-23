import { createHash, timingSafeEqual } from "node:crypto";

const digestOf = (value: string) => createHash("sha256").update(value).digest();

/**
 * Both sides are hashed first, so `timingSafeEqual` always compares equal lengths and the time
 * taken says nothing about how much of the token matched, or how long the expected token is.
 */
export const isMatchingToken = (received: string, expected: string) =>
  timingSafeEqual(digestOf(received), digestOf(expected));

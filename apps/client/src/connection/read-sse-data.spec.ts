import { describe, expect, it } from "vitest";

import { readSseData } from "./read-sse-data";

describe("readSseData", () => {
  it("reads the data field and drops the one space after the colon", () => {
    expect(readSseData('id: 7\ndata: {"a":1}')).toBe('{"a":1}');
  });

  it("joins several data lines with newlines", () => {
    expect(readSseData("data: first\ndata:second")).toBe("first\nsecond");
  });

  it("returns null for a frame without data", () => {
    expect(readSseData(": keep-alive")).toBeNull();
  });
});

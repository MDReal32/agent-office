import { describe, expect, it } from "vitest";

import { splitSseFrames } from "./split-sse-frames";

describe("splitSseFrames", () => {
  it("returns complete frames and keeps the unfinished rest", () => {
    expect(splitSseFrames("id: 1\ndata: a\n\nid: 2\ndata: b\n\nid: 3\nda")).toEqual({
      frames: ["id: 1\ndata: a", "id: 2\ndata: b"],
      rest: "id: 3\nda"
    });
  });

  it("treats CRLF line endings like LF", () => {
    expect(splitSseFrames("data: a\r\n\r\ndata: b")).toEqual({ frames: ["data: a"], rest: "data: b" });
  });

  it("completes a frame whose blank line arrives in the next chunk", () => {
    const first = splitSseFrames("data: a\n");
    expect(first.frames).toEqual([]);

    expect(splitSseFrames(`${first.rest}\n`)).toEqual({ frames: ["data: a"], rest: "" });
  });
});

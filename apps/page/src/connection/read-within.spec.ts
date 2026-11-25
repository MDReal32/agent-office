import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { readWithin } from "./read-within";
import { StreamSilentError } from "./stream-silent-error";

describe("readWithin", () => {
  beforeEach(() => {
    vi.useFakeTimers();
  });

  afterEach(() => {
    vi.useRealTimers();
  });

  it("returns a chunk that comes in time", async () => {
    const reader = new ReadableStream<string>({ start: controller => controller.enqueue("data") }).getReader();

    await expect(readWithin(reader, 1000)).resolves.toEqual({ done: false, value: "data" });
  });

  it("fails when the stream stays silent past the limit", async () => {
    const reader = new ReadableStream<string>().getReader();
    const read = readWithin(reader, 1000);
    const failure = expect(read).rejects.toBeInstanceOf(StreamSilentError);

    await vi.advanceTimersByTimeAsync(1000);

    await failure;
  });
});

import { Subject } from "rxjs";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { STREAM_HEARTBEAT_MS } from "../const";
import { toEventStream } from "./to-event-stream";

describe("toEventStream", () => {
  beforeEach(() => {
    vi.useFakeTimers();
  });

  afterEach(() => {
    vi.useRealTimers();
  });

  it("sends each office event as data, and a heartbeat between them while the office is quiet", () => {
    const events = new Subject<{ type: "work.tool"; actorId: string; tool: string }>();
    const received: unknown[] = [];
    const subscription = toEventStream(events).subscribe(message => received.push(message));

    events.next({ type: "work.tool", actorId: "pm-coordinator", tool: "Read" });
    vi.advanceTimersByTime(STREAM_HEARTBEAT_MS * 2);
    subscription.unsubscribe();

    expect(received).toEqual([
      { data: { type: "work.tool", actorId: "pm-coordinator", tool: "Read" } },
      { type: "heartbeat", data: "" },
      { type: "heartbeat", data: "" }
    ]);
  });
});

import { OFFICE_EVENT } from "@example-org/office-api";
import { describe, expect, it } from "vitest";

import { parseOfficeEvents } from "./parse-office-events";

describe("parseOfficeEvents", () => {
  it("parses each frame's data as an office event and skips frames without data", () => {
    const frames = [
      'id: 1\ndata: {"type":"work.tool","actorId":"pm-coordinator","tool":"Read"}',
      ": keep-alive",
      'id: 2\ndata: {"type":"session.ended","reason":"closed"}'
    ];

    expect(parseOfficeEvents(frames)).toEqual([
      { type: OFFICE_EVENT.workTool, actorId: "pm-coordinator", tool: "Read" },
      { type: OFFICE_EVENT.sessionEnded, reason: "closed" }
    ]);
  });
});

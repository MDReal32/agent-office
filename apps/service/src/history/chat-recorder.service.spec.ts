import { mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import type { ChatMessageEvent } from "@example-org/office-api";
import { firstValueFrom } from "rxjs";
import { describe, expect, it } from "vitest";

import { OfficeEventBus } from "../events/office-event-bus.service";
import { ChatRecorderService } from "./chat-recorder.service";
import { OfficeHistoryService } from "./office-history.service";

const morning = {
  type: "chat.message",
  actorId: "founder",
  text: "Morning",
  conversationId: null
} satisfies ChatMessageEvent;

const startRecorder = (history: OfficeHistoryService) => {
  const events = new OfficeEventBus();
  const recorder = new ChatRecorderService(history, events);
  recorder.onModuleInit();

  return { events, recorder };
};

describe("ChatRecorderService", () => {
  it("writes down chat messages and reports to PM, and brings them back on the next start", async () => {
    const history = new OfficeHistoryService(mkdtempSync(join(tmpdir(), "office-history-")));
    const first = startRecorder(history);
    first.events.publish(morning);
    first.events.publish({ type: "work.tool", actorId: "pm-coordinator", tool: "Read" });
    first.events.publish({
      type: "work.finished",
      actorId: "ba-assistant",
      taskId: "task-1",
      status: "completed",
      summary: "The brief is clear.",
      usage: null,
      sessionId: null
    });
    first.events.publish({
      type: "work.finished",
      actorId: "Explore",
      taskId: "task-2",
      status: "completed",
      summary: "Found it.",
      usage: null,
      sessionId: "464ad7ab"
    });
    first.recorder.onModuleDestroy();

    const second = startRecorder(history);

    expect(await firstValueFrom(second.events.stream())).toEqual({
      type: "chat.restored",
      messages: [
        morning,
        { type: "chat.message", actorId: "ba-assistant", text: "The brief is clear.", conversationId: null }
      ]
    });
    expect(history.readChat()).toHaveLength(2);
  });

  it("restores nothing when there is no history", async () => {
    const history = new OfficeHistoryService(mkdtempSync(join(tmpdir(), "office-history-")));
    const { events } = startRecorder(history);
    events.publish(morning);

    expect(await firstValueFrom(events.stream())).toEqual(morning);
  });
});

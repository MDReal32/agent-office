import { appendFileSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import type { ChatMessageEvent } from "@example-org/office-api";
import { describe, expect, it } from "vitest";

import { CHAT_HISTORY_FILE, CHAT_HISTORY_LIMIT, PM_SESSION_FILE } from "./const";
import { OfficeHistoryService } from "./office-history.service";

const message = (text: string) =>
  ({ type: "chat.message", actorId: "founder", text, conversationId: null }) satisfies ChatMessageEvent;

const createHistory = () => {
  const directory = mkdtempSync(join(tmpdir(), "office-history-"));
  return { directory, history: new OfficeHistoryService(join(directory, "history")) };
};

describe("OfficeHistoryService", () => {
  it("reads back the chat it wrote, in order, and nothing before anything was written", () => {
    const { history } = createHistory();
    expect(history.readChat()).toEqual([]);

    history.appendChat(message("Morning"));
    history.appendChat({ ...message("Done"), actorId: "session-464ad7ab", conversationId: "session-464ad7ab" });

    expect(history.readChat()).toEqual([
      message("Morning"),
      { ...message("Done"), actorId: "session-464ad7ab", conversationId: "session-464ad7ab" }
    ]);
  });

  it("keeps only the last messages, cutting the file down to them", () => {
    const { directory, history } = createHistory();
    for (let index = 0; index <= CHAT_HISTORY_LIMIT; index++) {
      history.appendChat(message(`message ${index}`));
    }

    const chat = history.readChat();

    expect(chat).toHaveLength(CHAT_HISTORY_LIMIT);
    expect(chat[0]?.text).toBe("message 1");
    expect(
      readFileSync(join(directory, "history", CHAT_HISTORY_FILE), "utf8")
        .trim()
        .split("\n")
    ).toHaveLength(CHAT_HISTORY_LIMIT);
  });

  it("leaves out a line that can't be read, such as one a crash cut short", () => {
    const { directory, history } = createHistory();
    history.appendChat(message("Morning"));
    appendFileSync(join(directory, "history", CHAT_HISTORY_FILE), '{"type":"chat.mess');

    expect(history.readChat()).toEqual([message("Morning")]);
  });

  it("keeps PM's session id, and forgets one it can't read", () => {
    const { directory, history } = createHistory();
    expect(history.readPmSessionId()).toBeNull();

    history.writePmSessionId("pm-1");
    expect(history.readPmSessionId()).toBe("pm-1");

    writeFileSync(join(directory, "history", PM_SESSION_FILE), "{}");
    expect(history.readPmSessionId()).toBeNull();
  });
});

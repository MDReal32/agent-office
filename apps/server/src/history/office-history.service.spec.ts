import type { ChatMessageEvent } from "@agent-office/api";
import { describe, expect, it } from "vitest";

import { openTestDatabase } from "../database/testing/open-test-database";
import { CHAT_HISTORY_LIMIT } from "./const";
import { OfficeHistoryService } from "./office-history.service";

const message = (text: string) =>
  ({ type: "chat.message", actorId: "founder", text, conversationId: null }) satisfies ChatMessageEvent;

const createHistory = () => {
  const database = openTestDatabase();
  return { database, history: new OfficeHistoryService(database) };
};

describe("OfficeHistoryService", () => {
  it("reads back the chat it wrote, in order, with its images, and nothing before anything was written", () => {
    const { history } = createHistory();
    expect(history.readChat()).toEqual([]);

    history.appendChat(message("Morning"));
    history.appendChat({
      ...message("Done"),
      actorId: "session-464ad7ab",
      conversationId: "session-464ad7ab",
      imageIds: ["a.png"]
    });

    expect(history.readChat()).toEqual([
      message("Morning"),
      { ...message("Done"), actorId: "session-464ad7ab", conversationId: "session-464ad7ab", imageIds: ["a.png"] }
    ]);
  });

  it("keeps only the last messages, deleting the older ones", () => {
    const { database, history } = createHistory();
    for (let index = 0; index <= CHAT_HISTORY_LIMIT; index++) {
      history.appendChat(message(`message ${index}`));
    }

    const chat = history.readChat();

    expect(chat).toHaveLength(CHAT_HISTORY_LIMIT);
    expect(chat[0]?.text).toBe("message 1");
    expect(database.prepare("SELECT COUNT(*) AS count FROM chat_messages").get()).toEqual({
      count: CHAT_HISTORY_LIMIT
    });
  });

  it("keeps PM's session id and each agent's, replacing them when they change", () => {
    const { history } = createHistory();
    expect(history.readPmSessionId()).toBeNull();
    expect(history.readAgentSessionId("hr")).toBeNull();

    history.writePmSessionId("pm-1");
    history.writePmSessionId("pm-2");
    history.writeAgentSessionId("hr", "hr-1");

    expect(history.readPmSessionId()).toBe("pm-2");
    expect(history.readAgentSessionId("hr")).toBe("hr-1");
  });
});

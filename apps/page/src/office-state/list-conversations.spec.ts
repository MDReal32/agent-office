import { describe, expect, it } from "vitest";

import { latestConversationId } from "./latest-conversation-id";
import { listConversations } from "./list-conversations";
import type { ChatEntry } from "./types/chat-entry";

const entry = (id: number, conversationId: string | null): ChatEntry => ({
  id,
  actorId: "founder",
  text: "hi",
  conversationId
});

describe("listConversations", () => {
  it("lists PM's conversation alone before anything is said", () => {
    expect(listConversations([])).toEqual([null]);
    expect(latestConversationId([])).toBeNull();
  });

  it("lists every session once, in the order it first spoke, after PM's", () => {
    const chat = [entry(0, "session-b"), entry(1, null), entry(2, "session-a"), entry(3, "session-b")];

    expect(listConversations(chat)).toEqual([null, "session-b", "session-a"]);
    expect(latestConversationId(chat)).toBe("session-b");
  });
});

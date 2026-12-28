import { describe, expect, it } from "vitest";

import { latestConversationId } from "./latest-conversation-id";
import type { ChatEntry } from "./types/chat-entry";

const saidIn = (...conversationIds: (string | null)[]): ChatEntry[] =>
  conversationIds.map((conversationId, id) => ({ id, actorId: "somebody", text: "Hi.", conversationId, imageIds: [] }));

describe("latestConversationId", () => {
  it("opens the conversation something was last said in", () => {
    expect(latestConversationId(saidIn(null, "devops-engineer"))).toBe("devops-engineer");
    expect(latestConversationId(saidIn("devops-engineer", null))).toBeNull();
    expect(latestConversationId([])).toBeNull();
  });

  it("never opens a session outside the office by itself, since nobody can be written to there", () => {
    expect(latestConversationId(saidIn(null, "session-464ad7ab"))).toBeNull();
    expect(latestConversationId(saidIn("devops-engineer", "session-464ad7ab"))).toBe("devops-engineer");
  });
});

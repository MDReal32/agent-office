import { describe, expect, it } from "vitest";

import { rememberSaidTexts } from "./remember-said-texts";

describe("rememberSaidTexts", () => {
  it("keeps each session's latest message of its current turn, by desk, and nothing of PM's chat", () => {
    const said = rememberSaidTexts([
      { actorId: "founder", text: "Fix the labels", conversationId: "session-464ad7ab" },
      { actorId: "session-464ad7ab", text: "Looking at them.", conversationId: "session-464ad7ab" },
      { actorId: "session-464ad7ab", text: "Fixed.", conversationId: "session-464ad7ab" },
      { actorId: "session-9f3c1e20", text: "Done.", conversationId: "session-9f3c1e20" },
      { actorId: "founder-octocat", text: "Thanks, next one", conversationId: "session-9f3c1e20" },
      { actorId: "pm-coordinator", text: "Morning", conversationId: null }
    ]);

    expect([...said]).toEqual([["session-464ad7ab", { messageId: null, text: "Fixed." }]]);
  });
});

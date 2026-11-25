import { describe, expect, it } from "vitest";

import { ConversationNotWritableException } from "../exceptions/conversation-not-writable.exception";
import { findAddressee } from "./find-addressee";

const agentIds = ["devops-engineer", "Explore"];

describe("findAddressee", () => {
  it("hands a message in PM's chat to PM, or to the agent it addresses with @", () => {
    expect(findAddressee(null, "Morning", agentIds)).toBeNull();
    expect(findAddressee(null, "@devops-engineer check the ports", agentIds)).toBe("devops-engineer");
  });

  it("hands a message in an agent's conversation to that agent, whatever it mentions", () => {
    expect(findAddressee("Explore", "ask @devops-engineer too", agentIds)).toBe("Explore");
  });

  it("refuses a conversation it can't write to, such as a Claude Code session's", () => {
    expect(() => findAddressee("session-464ad7ab", "Hello", agentIds)).toThrow(ConversationNotWritableException);
  });
});

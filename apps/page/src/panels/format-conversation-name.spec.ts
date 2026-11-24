import type { Occupant } from "@example-org/office-api";
import { describe, expect, it } from "vitest";

import { formatChatAuthor } from "./format-chat-author";
import { formatConversationName } from "./format-conversation-name";

const assistantDesk: Occupant = {
  id: "session-464ad7ab",
  kind: "agent",
  roomId: "management",
  department: null,
  person: {
    name: "Nurlan",
    gender: "male",
    look: {
      skin: "#d8a47f",
      hair: "curly",
      hairColor: "#2b1b12",
      top: "#d97757",
      bottom: "#334155",
      glasses: false,
      beard: false
    }
  }
};

describe("formatConversationName", () => {
  it("names PM's conversation PM", () => {
    expect(formatConversationName(null, undefined)).toBe("PM");
  });

  it("names a session's conversation after the person at its desk", () => {
    expect(formatConversationName("session-464ad7ab", assistantDesk)).toBe("Nurlan · 464ad7ab");
  });
});

describe("formatChatAuthor", () => {
  it("signs a session's replies with the assistant's name and role", () => {
    expect(formatChatAuthor("session-464ad7ab", assistantDesk)).toEqual({ name: "Nurlan", role: "Assistant" });
  });
});

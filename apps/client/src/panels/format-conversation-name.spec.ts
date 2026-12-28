import type { Occupant } from "@agent-office/api";
import { describe, expect, it } from "vitest";

import { createOfficeState } from "../office-state/create-office-state";
import { CAPTURED_FLOOR_PLAN } from "../testing/captured-floor-plan";
import { findChatAuthor } from "./find-chat-author";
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
  it("names the coordinator's conversation after the coordinator", () => {
    expect(formatConversationName(null, undefined, "Aysel")).toBe("Aysel");
  });

  it("names a session's conversation after the person at its desk", () => {
    expect(formatConversationName("session-464ad7ab", assistantDesk, "Aysel")).toBe("Nurlan · 464ad7ab");
  });

  it("names an agent's conversation after its person and role", () => {
    const devops: Occupant = { ...assistantDesk, id: "devops-engineer", roomId: "systems", department: "devops" };

    expect(formatConversationName("devops-engineer", devops, "Aysel")).toBe("Nurlan · DevOps engineer");
    expect(formatConversationName("Explore", undefined, "Aysel")).toBe("Explore");
  });
});

describe("formatChatAuthor", () => {
  it("signs a session's replies with the assistant's name and role", () => {
    expect(formatChatAuthor("session-464ad7ab", assistantDesk)).toEqual({ name: "Nurlan", role: "Assistant" });
  });
});

describe("findChatAuthor", () => {
  it("names a session with no desk, such as one from before a restart, after the assistant", () => {
    const office = { ...createOfficeState(CAPTURED_FLOOR_PLAN), assistant: assistantDesk.person };
    const author = findChatAuthor(office, "session-0f3e9a12");

    expect(author && formatChatAuthor("session-0f3e9a12", author)).toEqual({ name: "Nurlan", role: "Assistant" });
    expect(formatConversationName("session-0f3e9a12", author, "Aysel")).toBe("Nurlan · 0f3e9a12");
  });

  it("finds nobody for an actor that is neither at a desk nor a session", () => {
    expect(findChatAuthor(createOfficeState(CAPTURED_FLOOR_PLAN), "gone-agent")).toBeUndefined();
  });
});

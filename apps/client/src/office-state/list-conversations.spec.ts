import { describe, expect, it } from "vitest";

import { CAPTURED_FLOOR_PLAN } from "../testing/captured-floor-plan";
import { createOfficeState } from "./create-office-state";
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
    expect(listConversations({ chat: [], desks: new Map() })).toEqual([null]);
    expect(latestConversationId([])).toBeNull();
  });

  it("lists every session once, in the order it first spoke, after PM's", () => {
    const chat = [entry(0, "session-b"), entry(1, null), entry(2, "session-a"), entry(3, "session-b")];

    expect(listConversations({ chat, desks: new Map() })).toEqual([null, "session-b", "session-a"]);
    expect(latestConversationId(chat)).toBe("session-b");
  });

  it("lists a session at a desk that has said nothing yet, after those that have", () => {
    const desk = createOfficeState(CAPTURED_FLOOR_PLAN).desks.get("pm-coordinator");
    if (!desk) {
      throw new Error("no PM desk in the captured floor plan");
    }
    const desks = new Map([["session-c", { ...desk, occupant: { ...desk.occupant, id: "session-c" } }]]);

    expect(listConversations({ chat: [entry(0, "session-a")], desks })).toEqual([null, "session-a", "session-c"]);
  });
});

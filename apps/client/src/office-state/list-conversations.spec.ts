import type { Coordination, Occupant } from "@agent-office/api";
import { describe, expect, it } from "vitest";

import { createOfficeState } from "./create-office-state";
import { listConversations } from "./list-conversations";
import type { ChatEntry } from "./types/chat-entry";

const agent = (id: string, coordination?: Coordination): Occupant => ({
  id,
  kind: "agent",
  roomId: "lobby",
  department: null,
  person: null,
  coordination
});

const office = (occupants: Occupant[], chat: ChatEntry[] = []) => ({
  ...createOfficeState({ rooms: [], occupants, coordinator: "coordinator", assistant: null, present: [] }),
  chat
});

const entry = (id: number, conversationId: string | null): ChatEntry => ({
  id,
  actorId: "founder",
  text: "hi",
  conversationId
});

describe("listConversations", () => {
  it("lists every coordinator and agent before anything is said", () => {
    const occupants = [
      agent("coordinator", { repository: null, isMaster: true }),
      agent("shop-coordinator", { repository: "shop", isMaster: false }),
      agent("hr"),
      { ...agent("founder-octocat"), kind: "person" as const }
    ];

    expect(listConversations(office(occupants))).toEqual({ coordinators: [null, "shop-coordinator"], agents: ["hr"] });
  });

  it("leaves Claude Code sessions out, and keeps an agent whose desk is gone", () => {
    const occupants = [agent("coordinator"), agent("session-464ad7ab"), agent("hr")];
    const chat = [entry(0, "session-464ad7ab"), entry(1, "session-0f3e9a12"), entry(2, "designer"), entry(3, "hr")];

    expect(listConversations(office(occupants, chat))).toEqual({ coordinators: [null], agents: ["hr", "designer"] });
  });
});

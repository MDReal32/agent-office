import type { Occupant } from "@agent-office/api";
import { describe, expect, it } from "vitest";

import { createOfficeState } from "../office-state/create-office-state";
import { CAPTURED_FLOOR_PLAN } from "../testing/captured-floor-plan";
import { findChatAuthor } from "./find-chat-author";
import { formatChatAuthor } from "./format-chat-author";

const coordinator: Occupant = {
  id: "coordinator",
  kind: "agent",
  roomId: "lobby",
  department: null,
  person: {
    name: "Aysel",
    gender: "female",
    look: {
      skin: "#d8a47f",
      hair: "bun",
      hairColor: "#2b1b12",
      top: "#d97757",
      bottom: "#334155",
      glasses: false,
      beard: false
    }
  },
  coordination: { repository: "shop", isMaster: false }
};

describe("formatChatAuthor", () => {
  it("says what a coordinator coordinates", () => {
    expect(formatChatAuthor("coordinator", coordinator)).toEqual({ name: "Aysel", role: "Coordinator of shop" });
    expect(
      formatChatAuthor("coordinator", { ...coordinator, coordination: { repository: null, isMaster: true } }).role
    ).toBe("Master coordinator");
  });

  it("names a coordinator nobody described by the repository alone", () => {
    expect(formatChatAuthor("coordinator", { ...coordinator, person: null })).toEqual({
      name: "Coordinator of shop",
      role: null
    });
  });
});

describe("findChatAuthor", () => {
  it("finds nobody for an actor without a desk", () => {
    expect(findChatAuthor(createOfficeState(CAPTURED_FLOOR_PLAN), "gone-agent")).toBeUndefined();
  });
});

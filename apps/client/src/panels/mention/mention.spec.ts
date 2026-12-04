import type { Occupant } from "@agent-office/api";
import { describe, expect, it } from "vitest";

import { findActiveMention } from "./find-active-mention";
import { insertMention } from "./insert-mention";
import { listMentionCandidates } from "./list-mention-candidates";

const agent = (id: string, name: string | null = null): Occupant => ({
  id,
  kind: "agent",
  roomId: "lobby",
  department: null,
  person: name ? { name, gender: "male", look: {} as never } : null
});

describe("mentions", () => {
  it("finds the @ word the caret is in, and nothing in an email address or plain text", () => {
    expect(findActiveMention("ask @dev", 8)).toEqual({ start: 4, query: "dev" });
    expect(findActiveMention("@", 1)).toEqual({ start: 0, query: "" });
    expect(findActiveMention("root@example", 14)).toBeNull();
    expect(findActiveMention("ask @dev now", 12)).toBeNull();
  });

  it("puts the chosen agent's id in place of the word being typed, with the caret after it", () => {
    expect(insertMention("ask @dev please", 8, { start: 4, query: "dev" }, "devops-engineer")).toEqual({
      text: "ask @devops-engineer please",
      caret: 21
    });
  });

  it("offers agents by id or person's name, never the coordinator or a session's desk", () => {
    const occupants = [
      agent("pm-coordinator", "Aysel"),
      agent("devops-engineer", "Elvin"),
      agent("Explore"),
      agent("session-464ad7ab"),
      { ...agent("founder"), kind: "person" as const }
    ];

    expect(listMentionCandidates(occupants, "pm-coordinator", "").map(({ id }) => id)).toEqual([
      "devops-engineer",
      "Explore"
    ]);
    expect(listMentionCandidates(occupants, "pm-coordinator", "elv").map(({ id }) => id)).toEqual(["devops-engineer"]);
  });
});

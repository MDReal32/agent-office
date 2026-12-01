import type { Occupant } from "@example-org/office-api";
import { describe, expect, it } from "vitest";

import { describeBusyActors } from "./describe-busy-actors";

const session: Occupant = {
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

describe("describeBusyActors", () => {
  it("names an actor by the person at its desk, with its id beside it", () => {
    expect(describeBusyActors(["session-464ad7ab"], [session])).toEqual(["Nurlan (session-464ad7ab) is working"]);
  });

  it("names an actor no person plays, or one without a desk, by its id", () => {
    const lobbyAgent: Occupant = { ...session, id: "Explore", person: null };

    expect(describeBusyActors(["Explore", "qa-e2e"], [session, lobbyAgent])).toEqual([
      "Explore is working",
      "qa-e2e is working"
    ]);
  });
});

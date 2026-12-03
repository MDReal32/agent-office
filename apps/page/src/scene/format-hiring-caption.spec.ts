import { describe, expect, it } from "vitest";

import { formatHiringCaption } from "./format-hiring-caption";

const OCCUPANT = {
  id: "e2e-tester",
  kind: "agent",
  roomId: "qa",
  department: "qa",
  person: null
} as const;

describe("formatHiringCaption", () => {
  it("names the pull request an agent waits for", () => {
    expect(
      formatHiringCaption({
        ...OCCUPANT,
        hiring: { number: 42, url: "https://github.com/example-org/workspace/pull/42" }
      })
    ).toBe("hiring · PR #42");
  });

  it("shows nothing for an agent already hired", () => {
    expect(formatHiringCaption(OCCUPANT)).toBeNull();
  });
});

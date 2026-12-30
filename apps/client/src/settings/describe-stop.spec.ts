import { describe, expect, it } from "vitest";

import { describeStop } from "./describe-stop";

describe("describeStop", () => {
  const usual = { stopAt: 80, pauseAt: 85, usualStopAt: 80, isChosen: false, until: null, hold: null };
  const chosen = { ...usual, stopAt: 90, pauseAt: 95, isChosen: true };

  it("says where the office stops and pauses", () => {
    expect(describeStop(usual, "en-US")).toBe(
      "The office starts nothing new from 80% and pauses at 85%. That is the usual."
    );
  });

  it("says what using the whole limit means", () => {
    expect(describeStop({ ...chosen, stopAt: 100, pauseAt: 100 }, "en-US")).toMatch(
      /^The office works until the limit is used up/
    );
  });

  it("says when a chosen stop ends and what counts then", () => {
    const until = new Date(2027, 0, 5, 18, 0).toISOString();

    expect(describeStop({ ...chosen, until }, "en-GB")).toMatch(
      /from 90% and pauses at 95%\. That holds until Tuesday.*5 January.*18:00, then 80% counts again\.$/
    );
    expect(describeStop(chosen, "en-US")).toMatch(/until you change it\.$/);
  });
});

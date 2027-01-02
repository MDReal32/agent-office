import { describe, expect, it } from "vitest";

import { describeStop } from "./describe-stop";

describe("describeStop", () => {
  const usual = {
    noNewJobsAt: 75,
    stopAt: 80,
    pauseAt: 85,
    usualStopAt: 80,
    isChosen: false,
    until: null,
    hold: null
  };
  const chosen = { ...usual, noNewJobsAt: 85, stopAt: 90, pauseAt: 95, isChosen: true };

  it("says where the office stops and pauses", () => {
    expect(describeStop(usual, "en-US")).toBe(
      "The office takes no new jobs from 75%, lets its agents finish from 80%, and makes them save and pause at 85%. That is the usual."
    );
  });

  it("says what using the whole limit means", () => {
    expect(describeStop({ ...chosen, noNewJobsAt: 95, stopAt: 100, pauseAt: 100 }, "en-US")).toMatch(
      /^The office takes no new jobs from 95%\. What it began goes on until the limit is used up/
    );
  });

  it("says when a chosen stop ends and what counts then", () => {
    const until = new Date(2027, 0, 5, 18, 0).toISOString();

    expect(describeStop({ ...chosen, until }, "en-GB")).toMatch(
      /from 90%, and makes them save and pause at 95%\. That holds until Tuesday.*5 January.*18:00, then 80% counts again\.$/
    );
    expect(describeStop(chosen, "en-US")).toMatch(/until you change it\.$/);
  });

  it("says what a stop waits for whose reset isn't known yet", () => {
    expect(describeStop({ ...chosen, hold: "next-reset" }, "en-US")).toMatch(
      /That holds until this limit's next reset, then 80% counts again\.$/
    );
  });
});

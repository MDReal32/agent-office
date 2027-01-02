import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { HANDLED_PROPOSALS_KEY, HANDLED_PROPOSALS_LIMIT } from "./const";
import { readHandledProposals } from "./read-handled-proposals";
import { saveHandledProposal } from "./save-handled-proposal";

describe("saveHandledProposal", () => {
  const stored = new Map<string, string>();

  beforeEach(() => {
    stored.clear();
    vi.stubGlobal("localStorage", {
      getItem: (key: string) => stored.get(key) ?? null,
      setItem: (key: string, value: string) => stored.set(key, value)
    });
  });

  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it("remembers each proposal once, the newest last", () => {
    saveHandledProposal("proposal-1");
    saveHandledProposal("proposal-2");

    expect(saveHandledProposal("proposal-1")).toEqual(["proposal-2", "proposal-1"]);
    expect(readHandledProposals()).toEqual(["proposal-2", "proposal-1"]);
  });

  it("drops the oldest past the limit", () => {
    for (let index = 0; index <= HANDLED_PROPOSALS_LIMIT; index += 1) {
      saveHandledProposal(`proposal-${index}`);
    }

    expect(readHandledProposals()).toHaveLength(HANDLED_PROPOSALS_LIMIT);
    expect(readHandledProposals()).not.toContain("proposal-0");
  });

  it("reads none handled from a stored value it can't use", () => {
    stored.set(HANDLED_PROPOSALS_KEY, "{broken");
    expect(readHandledProposals()).toEqual([]);

    stored.set(HANDLED_PROPOSALS_KEY, JSON.stringify([1, 2]));
    expect(readHandledProposals()).toEqual([]);
  });
});

import { describe, expect, it } from "vitest";

import { findMentionedAgent } from "./find-mentioned-agent";

const AGENTS = ["devops-engineer", "Plan", "superpowers:code-reviewer"];

describe("findMentionedAgent", () => {
  it("finds the agent a message addresses, wherever the mention stands", () => {
    expect(findMentionedAgent("@devops-engineer check the ports", AGENTS)).toBe("devops-engineer");
    expect(findMentionedAgent("please ask @superpowers:code-reviewer to look", AGENTS)).toBe(
      "superpowers:code-reviewer"
    );
  });

  it("drops the full stop or colon that ends the sentence after a mention", () => {
    expect(findMentionedAgent("this is one for @Plan.", AGENTS)).toBe("Plan");
    expect(findMentionedAgent("@Plan: how would you split it?", AGENTS)).toBe("Plan");
  });

  it("takes the first agent it knows and passes over other @ words", () => {
    expect(findMentionedAgent("@nobody and @Plan and @devops-engineer", AGENTS)).toBe("Plan");
  });

  it("finds nothing in a message without a known agent, or in an email address", () => {
    expect(findMentionedAgent("what is PM doing?", AGENTS)).toBeNull();
    expect(findMentionedAgent("write to root@Plan.example", AGENTS)).toBeNull();
  });
});

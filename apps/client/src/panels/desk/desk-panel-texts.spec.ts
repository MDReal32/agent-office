import type { DeskDetails } from "@agent-office/api";
import { describe, expect, it } from "vitest";

import { describeModel } from "./describe-model";
import { describeStatus } from "./describe-status";
import { findLastWords } from "./find-last-words";
import { formatModel } from "./format-model";
import { formatTool } from "./format-tool";

const NOON = Date.parse("2026-12-30T12:00:00Z");

describe("describeStatus", () => {
  it("says for how long somebody works or rests, and when they were done", () => {
    expect(describeStatus("working", "2026-12-30T11:55:10Z", NOON, "en-US")).toBe("Working for 4 min");
    expect(describeStatus("idle", "2026-12-30T09:30:00Z", NOON, "en-US")).toBe("Idle for 2 hr");
    expect(describeStatus("done", "2026-12-28T11:00:00Z", NOON, "en-US")).toBe("Reported back 2 days ago");
    expect(describeStatus("working", "2026-12-30T11:59:50Z", NOON, "en-US")).toBe("Working since just now");
    expect(describeStatus("idle", null, NOON, "en-US")).toBe("Idle");
  });
});

describe("describeModel", () => {
  const details: DeskDetails = {
    about: null,
    model: "opus",
    backupModel: "sonnet",
    runningModel: null,
    effort: "high",
    tools: null,
    since: null,
    features: null
  };

  it("names the model that runs, and while nobody works the one they begin with", () => {
    expect(describeModel({ ...details, runningModel: "claude-sonnet-5-6" })).toBe("Sonnet 5.6, high effort");
    expect(describeModel(details)).toBe("opus, high effort");
    expect(describeModel({ ...details, model: null, backupModel: null, effort: null })).toBe("the plan's usual model");
  });
});

describe("formatModel", () => {
  it("says a model's full name as people do", () => {
    expect(formatModel("claude-fable-5-2")).toBe("Fable 5.2");
    expect(formatModel("claude-haiku-4-5-20251001")).toBe("Haiku 4.5");
    expect(formatModel("claude-opus-5")).toBe("Opus 5");
    expect(formatModel("opus")).toBe("opus");
  });
});

describe("formatTool", () => {
  it("reads a server's tool as words and leaves the others", () => {
    expect(formatTool("mcp__browser__browser_take_screenshot")).toBe("browser: take screenshot");
    expect(formatTool("mcp__thread__say")).toBe("thread: say");
    expect(formatTool("Bash")).toBe("Bash");
  });
});

describe("findLastWords", () => {
  const said = (actorId: string, text: string, id: number) => ({ id, actorId, text, conversationId: null });

  it("finds what somebody said last as one plain line", () => {
    const chat = [
      said("aysel", "Hi", 1),
      said("aysel", "**Done:**\n- the `cart`\n- a sale", 2),
      said("orkhan", "Ok", 3)
    ];

    expect(findLastWords(chat, "aysel")).toBe("Done: the cart a sale");
    expect(findLastWords(chat, "leyla")).toBeNull();
    expect(findLastWords([said("aysel", "word ".repeat(100), 1)], "aysel")).toMatch(/word…$/);
  });
});

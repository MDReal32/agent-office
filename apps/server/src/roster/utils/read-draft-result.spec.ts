import { describe, expect, it } from "vitest";

import { AgentDraftFailedException } from "../exceptions/agent-draft-failed.exception";
import type { DraftQueryMessage } from "../types/draft-query-message";
import { readDraftResult } from "./read-draft-result";

const ANSWER = {
  reply: "I drafted a frontend programmer.",
  roomId: "engineering",
  agent: {
    id: "frontend-programmer",
    description: "Builds the page.",
    department: "frontend",
    model: null,
    tools: ["Read", "Edit"],
    person: null,
    instructions: "You are the office's frontend programmer."
  }
};

const answer = async function* (...messages: DraftQueryMessage[]) {
  yield* messages;
};

describe("readDraftResult", () => {
  it("answers with Claude's reply, room and agent from the result's structured output", async () => {
    const drafted = await readDraftResult(
      answer({ type: "assistant" }, { type: "result", subtype: "success", structured_output: ANSWER })
    );

    expect(drafted).toEqual(ANSWER);
  });

  it("refuses a failed turn with its reason", async () => {
    await expect(readDraftResult(answer({ type: "result", subtype: "error_max_turns" }))).rejects.toThrow(
      "error_max_turns"
    );
  });

  it("refuses an answer that isn't a valid agent", async () => {
    const invalid = { ...ANSWER, agent: { ...ANSWER.agent, id: "Frontend Programmer" } };

    await expect(
      readDraftResult(answer({ type: "result", subtype: "success", structured_output: invalid }))
    ).rejects.toThrow(AgentDraftFailedException);
  });

  it("refuses a session that ends without a result", async () => {
    await expect(readDraftResult(answer({ type: "assistant" }))).rejects.toThrow("without an answer");
  });
});

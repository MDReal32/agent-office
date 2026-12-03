import type { DraftQueryMessage } from "../types/draft-query-message";
import type { DraftQueryParams } from "../types/draft-query-params";

/**
 * Stands in for Claude when drafting an agent: it answers with the structured output `readAnswer` gives
 * at the time, and keeps what it was asked.
 */
export const answerDraftAsClaude = (readAnswer: () => unknown, asked: DraftQueryParams[] = []) =>
  async function* (params: DraftQueryParams) {
    asked.push(params);
    yield { type: "system", subtype: "init" } satisfies DraftQueryMessage;
    yield { type: "result", subtype: "success", structured_output: readAnswer() } satisfies DraftQueryMessage;
  };

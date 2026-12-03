import { z } from "zod";

import { AgentDraftFailedException } from "../exceptions/agent-draft-failed.exception";
import { agentDraftAnswerSchema } from "../schema/agent-draft-answer.schema";
import type { DraftQueryMessage } from "../types/draft-query-message";

/**
 * Claude's answer, from the query's result. A failed turn, or an answer that isn't a valid agent, is
 * refused with the reason.
 */
export const readDraftResult = async (messages: AsyncIterable<DraftQueryMessage>) => {
  for await (const message of messages) {
    if (message.type !== "result") {
      continue;
    }
    if (message.subtype !== "success") {
      throw new AgentDraftFailedException(message.subtype ?? "the turn failed");
    }

    const drafted = agentDraftAnswerSchema.safeParse(message.structured_output);
    if (!drafted.success) {
      throw new AgentDraftFailedException(z.prettifyError(drafted.error));
    }
    return drafted.data;
  }

  throw new AgentDraftFailedException("the session ended without an answer");
};

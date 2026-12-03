import { AgentDraftFailedException } from "../exceptions/agent-draft-failed.exception";
import { agentDraftAnswerSchema } from "../schema/agent-draft-answer.schema";
import type { DraftQueryMessage } from "../types/draft-query-message";
import { readStructuredResult } from "./read-structured-result";

/**
 * Claude's answer, from the query's result. A failed turn, or an answer that isn't a valid agent, is
 * refused with the reason.
 */
export const readDraftResult = (messages: AsyncIterable<DraftQueryMessage>) =>
  readStructuredResult(messages, agentDraftAnswerSchema, reason => new AgentDraftFailedException(reason));

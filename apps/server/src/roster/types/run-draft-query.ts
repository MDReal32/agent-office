import type { DraftQueryMessage } from "./draft-query-message";
import type { DraftQueryParams } from "./draft-query-params";

/**
 * The Agent SDK's `query`, narrowed to what drafting an agent uses of it, so a test can answer for
 * Claude.
 */
export type RunDraftQuery = (params: DraftQueryParams) => AsyncIterable<DraftQueryMessage>;

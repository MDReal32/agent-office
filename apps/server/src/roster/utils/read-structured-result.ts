import { z } from "zod";

import type { DraftQueryMessage } from "../types/draft-query-message";

/**
 * The structured output of a query's result, checked against `schema`. A failed turn, an answer that
 * doesn't match, or a session that ends without a result, is refused with `failure` and the reason.
 */
export const readStructuredResult = async <Schema extends z.ZodType>(
  messages: AsyncIterable<DraftQueryMessage>,
  schema: Schema,
  failure: (reason: string) => Error
) => {
  for await (const message of messages) {
    if (message.type !== "result") {
      continue;
    }
    if (message.subtype !== "success") {
      throw failure(message.subtype ?? "the turn failed");
    }

    const answer = schema.safeParse(message.structured_output);
    if (!answer.success) {
      throw failure(z.prettifyError(answer.error));
    }
    return answer.data;
  }

  throw failure("the session ended without an answer");
};

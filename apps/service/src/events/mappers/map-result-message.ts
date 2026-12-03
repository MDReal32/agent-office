import type { TurnFinishedEvent, WorkFinishedEvent } from "@example-org/office-api";
import { OFFICE_EVENT } from "@example-org/office-api";

import type { SessionLead } from "../types/session-lead";
import type { TurnResult } from "../types/turn-result";

/**
 * The end of a turn. PM's ends PM's turn, with the session's running cost. An agent's own session
 * finishes the agent's work at its desk instead, with the session's id, so its closing text, already
 * said in its conversation, stays out of PM's chat.
 */
export const mapResultMessage = (message: TurnResult, lead: SessionLead) => {
  if (lead.conversationId === null) {
    return [
      {
        type: OFFICE_EVENT.turnFinished,
        actorId: lead.actorId,
        costUsd: message.total_cost_usd,
        isError: message.is_error
      } satisfies TurnFinishedEvent
    ];
  }

  return [
    {
      type: OFFICE_EVENT.workFinished,
      actorId: lead.actorId,
      taskId: message.session_id,
      status: message.is_error ? "failed" : "completed",
      summary: message.result ?? "",
      usage: null,
      sessionId: message.session_id
    } satisfies WorkFinishedEvent
  ];
};

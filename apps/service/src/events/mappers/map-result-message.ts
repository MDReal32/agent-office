import { PM_OCCUPANT } from "../../floor-plan/const";
import { OFFICE_EVENT } from "../const";
import type { TurnFinishedEvent } from "../types/turn-finished-event";
import type { TurnResult } from "../types/turn-result";

export const mapResultMessage = (message: TurnResult) => [
  {
    type: OFFICE_EVENT.turnFinished,
    actorId: PM_OCCUPANT.id,
    costUsd: message.total_cost_usd,
    isError: message.is_error
  } satisfies TurnFinishedEvent
];

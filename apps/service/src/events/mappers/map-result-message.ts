import type { TurnFinishedEvent } from "@example-org/office-api";
import { OFFICE_EVENT } from "@example-org/office-api";

import { PM_OCCUPANT } from "../../floor-plan/const";
import type { TurnResult } from "../types/turn-result";

export const mapResultMessage = (message: TurnResult) => [
  {
    type: OFFICE_EVENT.turnFinished,
    actorId: PM_OCCUPANT.id,
    costUsd: message.total_cost_usd,
    isError: message.is_error
  } satisfies TurnFinishedEvent
];

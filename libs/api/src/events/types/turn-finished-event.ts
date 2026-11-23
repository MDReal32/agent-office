import type { OFFICE_EVENT } from "../const";

/**
 * `costUsd` is the SDK's running estimate for the whole session so far, not for this turn alone.
 */
export interface TurnFinishedEvent {
  type: typeof OFFICE_EVENT.turnFinished;
  actorId: string;
  costUsd: number;
  isError: boolean;
}

import type { StopHold } from "./stop-hold";

/**
 * From how many percent of one window the office takes no new jobs, starts nothing at all and pauses, and
 * what the stop usually is. A chosen one counts until `until`, an ISO 8601 time. That is null for one that counts for good,
 * and while the reset it waits for isn't known. `hold` is how long it was chosen for, null for the usual one.
 */
export interface LimitStop {
  noNewJobsAt: number;
  stopAt: number;
  pauseAt: number;
  usualStopAt: number;
  isChosen: boolean;
  until: string | null;
  hold: StopHold | null;
}

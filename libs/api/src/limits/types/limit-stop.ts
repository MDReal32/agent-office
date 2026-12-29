/**
 * From how many percent of one window the office starts nothing new and pauses, and what the stop
 * usually is. A chosen one counts until `until`, an ISO 8601 time, or for good when that is null.
 */
export interface LimitStop {
  stopAt: number;
  pauseAt: number;
  usualStopAt: number;
  isChosen: boolean;
  until: string | null;
}

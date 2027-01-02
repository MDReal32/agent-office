export const LIMIT_STOPS_ROUTE = "limits/stops";

export const FULL_HOURS_ROUTE = "limits/full-hours";

/** The plan's two windows, as a stop's address names them. */
export const LIMIT_WINDOWS = ["five-hour", "weekly"] as const;

/**
 * How long a chosen stop holds before the usual one counts again. `next-reset` ends when its window starts
 * anew, and the other `next-` ones when the calendar turns in the company's time zone. A month is 30 days.
 */
export const STOP_HOLDS = [
  "next-reset",
  "always",
  "next-day",
  "next-week",
  "next-month",
  "day",
  "week",
  "month"
] as const;

export const LOWEST_STOP = 75;

export const HIGHEST_STOP = 100;

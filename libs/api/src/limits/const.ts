export const LIMIT_STOPS_ROUTE = "limits/stops";

/** The plan's two windows, as a stop's address names them. */
export const LIMIT_WINDOWS = ["five-hour", "weekly"] as const;

/** How long a chosen stop holds before the usual one counts again. A month is 30 days. */
export const STOP_HOLDS = ["day", "week", "month", "always"] as const;

export const LOWEST_STOP = 75;

export const HIGHEST_STOP = 100;

/**
 * How long one reading of the plan's limits is shared between the pages that ask, so several open
 * pages don't each make Claude Code ask Claude.
 */
export const PLAN_LIMITS_CACHE_MS = 30_000;

export const UNAVAILABLE_PLAN_LIMITS = { available: false, fiveHour: null, weekly: null };

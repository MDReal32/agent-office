import type { LimitLevel } from "./types/limit-level";

/**
 * How often the page reads the plan's limits again. The office keeps one reading for 30 seconds, so
 * reading more often would show nothing new.
 */
export const PLAN_LIMITS_POLL_MS = 60_000;

export const LIMIT_WARNING_PERCENT = 75;

export const LIMIT_DANGER_PERCENT = 90;

export const LIMIT_BAR_CLASS: Record<LimitLevel, string> = {
  ok: "bg-sky-400",
  warning: "bg-amber-400",
  danger: "bg-red-500"
};

export const LIMIT_PERCENT_CLASS: Record<LimitLevel, string> = {
  ok: "text-neutral-300",
  warning: "text-amber-300",
  danger: "text-red-400"
};

/**
 * The rows share their columns, so their bars are of one length whatever stands beside them.
 */
export const LIMIT_ROWS_CLASS = "grid grid-cols-[auto_minmax(1rem,1fr)_auto_auto] gap-x-2 gap-y-1";

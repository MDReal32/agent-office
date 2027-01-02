import type { LimitWindow, StopHold } from "@agent-office/api";

export const STOP_STEP = 5;

export const HOLD_LABEL: Record<StopHold, string> = {
  "next-reset": "Until the next reset",
  always: "Until I change it",
  "next-day": "Until the next day (00:00)",
  "next-week": "Until next week (Monday)",
  "next-month": "Until next month (the 1st)",
  day: "For 24 hours",
  week: "For 7 days",
  month: "For 30 days"
};

export const WINDOW_TITLE: Record<LimitWindow, string> = {
  "five-hour": "5-hour limit",
  weekly: "Weekly limit"
};

export const SETTINGS_CARD_CLASS = "flex flex-col gap-4 rounded-2xl border border-white/10 bg-neutral-900 p-4 sm:p-5";

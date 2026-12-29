import type { LimitWindow, StopHold } from "@agent-office/api";

export const STOP_STEP = 5;

export const HOLD_LABEL: Record<StopHold, string> = {
  day: "For a day",
  week: "For a week",
  month: "For a month",
  always: "Until I change it"
};

export const WINDOW_TITLE: Record<LimitWindow, string> = {
  "five-hour": "5-hour limit",
  weekly: "Weekly limit"
};

export const SETTINGS_CARD_CLASS = "flex flex-col gap-4 rounded-2xl border border-white/10 bg-neutral-900 p-4 sm:p-5";

import type { DeskStatus } from "../../office-state/types/desk-status";

export const DETAILS_REFRESH_MS = 15_000;

export const DESK_FEATURES_SHOWN = 4;

export const LAST_WORDS_MAX_LENGTH = 280;

export const DESK_DOT_CLASS: Record<DeskStatus, string> = {
  idle: "bg-neutral-500",
  working: "bg-green-500 animate-pulse motion-reduce:animate-none",
  done: "bg-sky-400",
  failed: "bg-red-500"
};

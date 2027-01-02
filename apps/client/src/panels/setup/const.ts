import type { PreparationState } from "@agent-office/api";

export const PREPARATION_LABEL: Record<PreparationState, string> = {
  waiting: "Waiting",
  running: "Getting ready",
  done: "Ready",
  failed: "Didn't work"
};

export const PREPARATION_CLASS: Record<PreparationState, string> = {
  waiting: "bg-white/10 text-neutral-300",
  running: "bg-sky-500/15 text-sky-300",
  done: "bg-green-500/15 text-green-300",
  failed: "bg-red-500/15 text-red-300"
};

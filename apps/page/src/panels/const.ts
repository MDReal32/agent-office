import type { PlanItemStatus } from "@example-org/office-api";

import type { ConnectionPhase } from "../connection/types/connection-phase";
import type { DeskStatus } from "../office-state/types/desk-status";

export const PHASE_LABEL: Record<ConnectionPhase, string> = {
  connecting: "Connecting",
  starting: "Waiting",
  live: "Live",
  reconnecting: "Reconnecting"
};

export const PHASE_DOT_CLASS: Record<ConnectionPhase, string> = {
  connecting: "bg-slate-400",
  starting: "bg-amber-400",
  live: "bg-green-500",
  reconnecting: "bg-amber-400"
};

/**
 * The look every panel floating over the office shares, so the scene shows through around them.
 */
export const FLOATING_CARD_CLASS =
  "pointer-events-auto rounded-2xl border border-white/10 bg-neutral-900/90 shadow-2xl shadow-black/40 backdrop-blur";

/**
 * The chat's two sizes. Both are limits on the card, never a change of position, so it grows between
 * them from where it stands at the bottom of the page instead of jumping.
 */
export const CHAT_COMPACT_CLASS = "min-h-0 max-h-[60vh] max-w-xl";

export const CHAT_FULLSCREEN_CLASS =
  "relative z-20 min-h-[calc(100dvh-2rem)] max-h-[calc(100dvh-2rem)] max-w-[calc(100vw-2rem)]";

/**
 * How close to its end the conversation must be scrolled to keep following new text; scrolled up
 * further, the founder is reading back and it stays put.
 */
export const STICK_TO_END_PX = 48;

export const PLAN_STEP_TEXT_CLASS: Record<PlanItemStatus, string> = {
  in_progress: "text-neutral-100",
  pending: "text-neutral-500",
  completed: "text-neutral-400"
};

export const PLAN_STEP_STATUS_LABEL: Record<PlanItemStatus, string> = {
  in_progress: "(in progress)",
  pending: "(to do)",
  completed: "(done)"
};

export const STATUS_LABEL: Record<DeskStatus, string> = {
  idle: "Idle",
  working: "Working",
  done: "Reported back",
  failed: "Failed"
};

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

export const STATUS_LABEL: Record<DeskStatus, string> = {
  idle: "Idle",
  working: "Working",
  done: "Reported back",
  failed: "Failed"
};

/**
 * A Claude Code session outside the office speaks in the chat as Claude, not under its desk's id.
 */
export const CLAUDE_AUTHOR_NAME = "Claude";

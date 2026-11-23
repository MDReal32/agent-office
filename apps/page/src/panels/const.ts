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

export const STATUS_LABEL: Record<DeskStatus, string> = {
  idle: "Idle",
  working: "Working",
  done: "Reported back",
  failed: "Failed"
};

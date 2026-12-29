import type { RepositoryConnection } from "@agent-office/api";

export const CONNECTION_TITLE: Record<RepositoryConnection["state"], string> = {
  asked: "Is this the right repository?",
  connecting: "Connecting…",
  failed: "It couldn't be connected"
};

export const DIALOG_BUTTON_CLASS =
  "min-h-11 flex-1 rounded-xl px-4 text-sm font-medium transition-colors disabled:opacity-50";

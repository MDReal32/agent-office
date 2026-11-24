import type { Person, PlanItem, Room, SessionEndedEvent } from "@example-org/office-api";

import type { ChatDraft } from "./chat-draft";
import type { ChatEntry } from "./chat-entry";
import type { DeskState } from "./desk-state";

/**
 * `costUsd` is the session's running estimate from PM's last finished turn, null before the first.
 * `turnInProgress` is true from a person's chat message until PM's turn ends. `assistant` is the
 * person the Claude Code sessions outside the office are played as. `plans` holds each task list
 * that is showing, by the id of whoever keeps it.
 */
export interface OfficeState {
  rooms: Room[];
  assistant: Person | null;
  desks: Record<string, DeskState>;
  chat: ChatEntry[];
  drafts: ChatDraft[];
  plans: Record<string, PlanItem[]>;
  costUsd: number | null;
  turnInProgress: boolean;
  lastTurnFailed: boolean;
  sessionEnded: SessionEndedEvent["reason"] | null;
}

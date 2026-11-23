import type { Room, SessionEndedEvent } from "@example-org/office-api";

import type { ChatEntry } from "./chat-entry";
import type { DeskState } from "./desk-state";

/**
 * `costUsd` is the session's running estimate from PM's last finished turn, null before the first.
 * `turnInProgress` is true from a person's chat message until PM's turn ends.
 */
export interface OfficeState {
  rooms: Room[];
  desks: Record<string, DeskState>;
  chat: ChatEntry[];
  costUsd: number | null;
  turnInProgress: boolean;
  lastTurnFailed: boolean;
  sessionEnded: SessionEndedEvent["reason"] | null;
}

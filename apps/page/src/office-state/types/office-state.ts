import type { AgentProposal, Person, PlanItem, Room, SessionEndedEvent } from "@agent-office/api";

import type { ChatDraft } from "./chat-draft";
import type { ChatEntry } from "./chat-entry";
import type { DeskState } from "./desk-state";

/**
 * `coordinator` is the id of the agent the chat talks to when it addresses no one. `costUsd` is the
 * session's running estimate from the coordinator's last finished turn, null before the first.
 * `turnInProgress` is true from a person's chat message until the coordinator's turn ends. `assistant` is the
 * person the Claude Code sessions outside the office are played as. `plans` holds each task list
 * that is showing, by the id of whoever keeps it. `agentProposal` is the newest agent an agent of the
 * office proposed, for the superadmin's editor to open, null before any.
 */
export interface OfficeState {
  rooms: Room[];
  coordinator: string;
  assistant: Person | null;
  desks: Record<string, DeskState>;
  chat: ChatEntry[];
  drafts: ChatDraft[];
  plans: Record<string, PlanItem[]>;
  costUsd: number | null;
  turnInProgress: boolean;
  lastTurnFailed: boolean;
  sessionEnded: SessionEndedEvent["reason"] | null;
  agentProposal: AgentProposal | null;
}

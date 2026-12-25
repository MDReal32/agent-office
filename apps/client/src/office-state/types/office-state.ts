import type { AgentProposal, Person, PlanItem, Room } from "@agent-office/api";

import type { ChatDraft } from "./chat-draft";
import type { ChatEntry } from "./chat-entry";
import type { DeskState } from "./desk-state";

/**
 * `coordinator` is the id of the agent the chat talks to when it addresses no one. `costUsd` is the
 * session's running estimate from the coordinator's last finished turn, null before the first.
 * `turnInProgress` is true from a person's chat message until the coordinator's turn ends. `assistant` is the
 * person the Claude Code sessions outside the office are played as. `plans` holds each task list
 * that is showing, by the id of whoever keeps it. `agentProposals` are the agents the office's agents
 * proposed, in the order they came, for the editor on the page to open one at a time. `briefChange` is another object
 * each time the company brief may stand differently, so whoever shows the brief reads it again. Desks and plans
 * are maps because an agent may have any name, and a plain object already has a `constructor`.
 */
export interface OfficeState {
  rooms: Room[];
  coordinator: string;
  assistant: Person | null;
  desks: ReadonlyMap<string, DeskState>;
  chat: ChatEntry[];
  drafts: ChatDraft[];
  plans: ReadonlyMap<string, PlanItem[]>;
  costUsd: number | null;
  turnInProgress: boolean;
  lastTurnFailed: boolean;
  pmStopped: boolean;
  agentProposals: AgentProposal[];
  briefChange: object;
}

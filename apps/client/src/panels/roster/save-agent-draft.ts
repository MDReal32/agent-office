import type { AgentEdit } from "@agent-office/api";

import { hasPlacementChanged } from "./has-placement-changed";
import { toAgentChanges } from "./to-agent-changes";
import type { SaveAgentDraftParams } from "./types/save-agent-draft-params";

/**
 * Saves a changed agent with its place in one request, so the office changes both or neither: it adds a
 * new department to the room picked for it, creates a new room, and refuses a department another room
 * holds. A new agent is hired instead: the office opens a pull request with its file and its place. A
 * room without a department, or a department without a room, is refused with what to change, unless the
 * form left the agent where it was, such as in the lobby because no room holds its department.
 */
export const saveAgentDraft = async ({ draft, existing, openedRoomId, change }: SaveAgentDraftParams) => {
  const { roomId, agent } = draft;
  const isPlaced = hasPlacementChanged(draft, existing, openedRoomId);
  if (isPlaced && agent.department === null && roomId !== null) {
    throw new Error(`Name the agent's department in the ${roomId} room, or clear the room to seat it in the lobby.`);
  }
  if (isPlaced && agent.department !== null && roomId === null) {
    throw new Error(`Pick a room for the ${agent.department} department.`);
  }
  if (!existing) {
    await change("/hires", "POST", draft);
    return;
  }

  await change(`/agents/${existing.id}`, "PUT", {
    roomId,
    agent: toAgentChanges(agent),
    replaces: { roomId: openedRoomId, agent: toAgentChanges(existing) }
  } satisfies AgentEdit);
};

import { FOUNDER_DESK_PREFIX, OFFICE_EVENT, type OfficeEvent } from "@agent-office/api";

import { appendAgentProposal } from "./append-agent-proposal";
import { appendChatDraft } from "./append-chat-draft";
import { appendChatEntry } from "./append-chat-entry";
import { applyFloorPlan } from "./apply-floor-plan";
import { FINISHED_DESK_STATUS } from "./const";
import { createDeskState } from "./create-desk-state";
import { dropChatDrafts } from "./drop-chat-drafts";
import { setPlan } from "./set-plan";
import { stripRoleSignature } from "./strip-role-signature";
import type { OfficeState } from "./types/office-state";
import { updateDesk } from "./update-desk";

export const reduceOfficeEvent = (state: OfficeState, event: OfficeEvent) => {
  switch (event.type) {
    case OFFICE_EVENT.occupantArrived:
      return { ...state, desks: new Map(state.desks).set(event.occupant.id, createDeskState(event.occupant)) };
    case OFFICE_EVENT.occupantLeft: {
      const desks = new Map(state.desks);
      desks.delete(event.actorId);
      return { ...state, desks };
    }
    case OFFICE_EVENT.floorPlanChanged:
      return applyFloorPlan(state, event.floorPlan);
    case OFFICE_EVENT.agentProposed:
      return appendAgentProposal(state, event.proposal);
    case OFFICE_EVENT.briefChanged:
      return { ...state, briefChange: event };
    case OFFICE_EVENT.presenceChanged:
      return updateDesk(state, event.actorId, { present: event.present });
    case OFFICE_EVENT.chatMessage: {
      const startsPmTurn = event.conversationId === null && event.actorId.startsWith(FOUNDER_DESK_PREFIX);
      const withMessage = appendChatEntry(dropChatDrafts(state, event.actorId, event.conversationId), event);
      return {
        ...withMessage,
        turnInProgress: state.turnInProgress || startsPmTurn,
        pmStopped: state.pmStopped && !startsPmTurn
      };
    }
    case OFFICE_EVENT.planUpdated:
      return setPlan(state, event);
    case OFFICE_EVENT.chatDelta:
      return appendChatDraft(state, event);
    case OFFICE_EVENT.chatRestored:
      return event.messages.reduce(appendChatEntry, state);
    case OFFICE_EVENT.workStarted:
      return updateDesk(state, event.actorId, {
        status: "working",
        assignment: event.assignment,
        tool: null,
        progress: null,
        summary: null,
        usage: null,
        refusedTool: null
      });
    case OFFICE_EVENT.workTool:
      return updateDesk(state, event.actorId, { status: "working", tool: event.tool });
    case OFFICE_EVENT.workProgressed:
      return updateDesk(state, event.actorId, {
        progress: event.summary ?? state.desks.get(event.actorId)?.progress ?? null,
        tool: event.tool ?? state.desks.get(event.actorId)?.tool ?? null,
        usage: event.usage
      });
    case OFFICE_EVENT.workFinished: {
      const summary = stripRoleSignature(event.summary);
      const finished = updateDesk(state, event.actorId, {
        status: FINISHED_DESK_STATUS[event.status],
        tool: null,
        summary,
        usage: event.usage ?? state.desks.get(event.actorId)?.usage ?? null
      });
      if (!state.desks.get(event.actorId) || !summary.trim() || event.sessionId !== null) {
        return finished;
      }

      return appendChatEntry(finished, { actorId: event.actorId, text: summary, conversationId: null });
    }
    case OFFICE_EVENT.permissionDenied:
      return event.actorId === null ? state : updateDesk(state, event.actorId, { refusedTool: event.tool });
    case OFFICE_EVENT.turnFinished: {
      const finished = updateDesk(dropChatDrafts(state, event.actorId), event.actorId, {
        status: event.isError ? "failed" : "idle",
        tool: null
      });
      return { ...finished, costUsd: event.costUsd, turnInProgress: false, lastTurnFailed: event.isError };
    }
    case OFFICE_EVENT.sessionEnded:
      return {
        ...updateDesk(dropChatDrafts(state, event.actorId), event.actorId, { status: "failed", tool: null }),
        turnInProgress: false,
        pmStopped: true
      };
  }
};

import { FOUNDER_DESK_PREFIX, OFFICE_EVENT, type OfficeEvent } from "@agent-office/api";

import { appendAgentProposal } from "./append-agent-proposal";
import { appendChatDraft } from "./append-chat-draft";
import { appendChatEntry } from "./append-chat-entry";
import { applyFloorPlan } from "./apply-floor-plan";
import { FINISHED_DESK_STATUS } from "./const";
import { createDeskState } from "./create-desk-state";
import { dropChatDrafts } from "./drop-chat-drafts";
import { findBrowserPage } from "./find-browser-page";
import { finishDeskWork } from "./finish-desk-work";
import { setPlan } from "./set-plan";
import { startDeskWork } from "./start-desk-work";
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
    case OFFICE_EVENT.connectionChanged:
      return { ...state, connectionChange: event };
    case OFFICE_EVENT.disconnectionChanged:
      return { ...state, disconnectionChange: event };
    case OFFICE_EVENT.presenceChanged:
      return updateDesk(state, event.actorId, desk => ({ ...desk, present: event.present }));
    case OFFICE_EVENT.chatMessage: {
      const startsPmTurn = event.conversationId === null && event.actorId.startsWith(FOUNDER_DESK_PREFIX);
      const isPmAnswer = event.conversationId === null && event.actorId === state.coordinator;
      const withMessage = appendChatEntry(dropChatDrafts(state, event.actorId, event.conversationId), event);
      return {
        ...withMessage,
        turnInProgress: startsPmTurn || (state.turnInProgress && !isPmAnswer),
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
      return updateDesk(state, event.actorId, desk => startDeskWork(desk, event.taskId, event.assignment));
    case OFFICE_EVENT.workTool:
      return updateDesk(state, event.actorId, desk => ({
        ...desk,
        status: "working",
        tool: event.tool,
        toolDetail: event.detail ?? null,
        browserPage: findBrowserPage(event) ?? desk.browserPage,
        isAtSomethingElse: desk.isAtSomethingElse || desk.officeWork.size === 0
      }));
    case OFFICE_EVENT.workProgressed:
      return updateDesk(state, event.actorId, desk => ({
        ...desk,
        progress: event.summary ?? desk.progress,
        tool: event.tool ?? desk.tool,
        toolDetail: event.tool && event.tool !== desk.tool ? null : desk.toolDetail,
        usage: event.usage
      }));
    case OFFICE_EVENT.workFinished: {
      const summary = stripRoleSignature(event.summary);
      const finished = updateDesk(state, event.actorId, desk => ({
        ...finishDeskWork(desk, FINISHED_DESK_STATUS[event.status], event.taskId),
        summary,
        usage: event.usage ?? desk.usage
      }));
      if (!state.desks.get(event.actorId) || !summary.trim() || event.sessionId !== null) {
        return finished;
      }

      return appendChatEntry(finished, { actorId: event.actorId, text: summary, conversationId: null });
    }
    case OFFICE_EVENT.permissionDenied:
      return event.actorId === null
        ? state
        : updateDesk(state, event.actorId, desk => ({ ...desk, refusedTool: event.tool }));
    case OFFICE_EVENT.turnFinished: {
      const finished = updateDesk(dropChatDrafts(state, event.actorId), event.actorId, desk =>
        finishDeskWork(desk, event.isError ? "failed" : "idle")
      );
      return { ...finished, costUsd: event.costUsd, turnInProgress: false, lastTurnFailed: event.isError };
    }
    case OFFICE_EVENT.sessionEnded:
      return {
        ...updateDesk(dropChatDrafts(state, event.actorId), event.actorId, desk => finishDeskWork(desk, "failed")),
        turnInProgress: false,
        pmStopped: true
      };
  }
};

import { OFFICE_EVENT, type OfficeEvent } from "@example-org/office-api";

import { FINISHED_DESK_STATUS } from "./const";
import { createDeskState } from "./create-desk-state";
import type { OfficeState } from "./types/office-state";
import { updateDesk } from "./update-desk";

export const reduceOfficeEvent = (state: OfficeState, event: OfficeEvent) => {
  switch (event.type) {
    case OFFICE_EVENT.occupantArrived:
      return { ...state, desks: { ...state.desks, [event.occupant.id]: createDeskState(event.occupant) } };
    case OFFICE_EVENT.chatMessage: {
      const chat = [...state.chat, { id: state.chat.length, actorId: event.actorId, text: event.text }];
      const isPerson = state.desks[event.actorId]?.occupant.kind === "person";
      return { ...state, chat, turnInProgress: state.turnInProgress || isPerson };
    }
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
        progress: event.summary ?? state.desks[event.actorId]?.progress ?? null,
        tool: event.tool ?? state.desks[event.actorId]?.tool ?? null,
        usage: event.usage
      });
    case OFFICE_EVENT.workFinished:
      return updateDesk(state, event.actorId, {
        status: FINISHED_DESK_STATUS[event.status],
        tool: null,
        summary: event.summary,
        usage: event.usage ?? state.desks[event.actorId]?.usage ?? null
      });
    case OFFICE_EVENT.permissionDenied:
      return event.actorId === null ? state : updateDesk(state, event.actorId, { refusedTool: event.tool });
    case OFFICE_EVENT.turnFinished: {
      const finished = updateDesk(state, event.actorId, { status: event.isError ? "failed" : "idle", tool: null });
      return { ...finished, costUsd: event.costUsd, turnInProgress: false, lastTurnFailed: event.isError };
    }
    case OFFICE_EVENT.sessionEnded:
      return { ...state, turnInProgress: false, sessionEnded: event.reason };
  }
};

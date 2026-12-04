import type { FloorPlan } from "@agent-office/api";

import { createDeskState } from "./create-desk-state";
import type { OfficeState } from "./types/office-state";

export const createOfficeState = (floorPlan: FloorPlan) =>
  ({
    rooms: floorPlan.rooms,
    coordinator: floorPlan.coordinator,
    assistant: floorPlan.assistant,
    desks: Object.fromEntries(
      floorPlan.occupants.map(occupant => [
        occupant.id,
        createDeskState(occupant, occupant.kind === "agent" || floorPlan.present.includes(occupant.id))
      ])
    ),
    chat: [],
    drafts: [],
    plans: {},
    costUsd: null,
    turnInProgress: false,
    lastTurnFailed: false,
    sessionEnded: null,
    agentProposal: null
  }) satisfies OfficeState;

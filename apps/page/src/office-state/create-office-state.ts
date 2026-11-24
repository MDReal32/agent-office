import type { FloorPlan } from "@example-org/office-api";

import { createDeskState } from "./create-desk-state";
import type { OfficeState } from "./types/office-state";

export const createOfficeState = (floorPlan: FloorPlan): OfficeState => ({
  rooms: floorPlan.rooms,
  assistant: floorPlan.assistant,
  desks: Object.fromEntries(floorPlan.occupants.map(occupant => [occupant.id, createDeskState(occupant)])),
  chat: [],
  drafts: [],
  plans: {},
  costUsd: null,
  turnInProgress: false,
  lastTurnFailed: false,
  sessionEnded: null
});

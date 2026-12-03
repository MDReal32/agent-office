import type { FloorPlan } from "@agent-office/api";

export interface ResetAction {
  kind: "reset";
  floorPlan: FloorPlan;
}

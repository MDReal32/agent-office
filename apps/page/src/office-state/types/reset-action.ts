import type { FloorPlan } from "@example-org/office-api";

export interface ResetAction {
  kind: "reset";
  floorPlan: FloorPlan;
}

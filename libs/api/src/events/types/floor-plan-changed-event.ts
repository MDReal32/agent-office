import type { FloorPlan } from "../../floor-plan/types/floor-plan";
import type { OFFICE_EVENT } from "../const";

/**
 * The whole floor plan again, after the workspace's rooms or agents changed while the office runs.
 */
export interface FloorPlanChangedEvent {
  type: typeof OFFICE_EVENT.floorPlanChanged;
  floorPlan: FloorPlan;
}

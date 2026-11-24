import type { PlanItemStatus } from "./plan-item-status";

export interface PlanItem {
  content: string;
  status: PlanItemStatus;
}

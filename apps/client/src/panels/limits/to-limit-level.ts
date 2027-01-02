import { LIMIT_DANGER_PERCENT, LIMIT_WARNING_PERCENT } from "./const";
import type { LimitLevel } from "./types/limit-level";

export const toLimitLevel = (utilization: number): LimitLevel => {
  if (utilization >= LIMIT_DANGER_PERCENT) {
    return "danger";
  }
  return utilization >= LIMIT_WARNING_PERCENT ? "warning" : "ok";
};

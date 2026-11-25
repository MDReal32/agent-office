import type { PlanLimitWindow } from "./plan-limit-window";

/**
 * The Claude plan's 5-hour and weekly usage windows the office's sessions run on. `available` is
 * false when plan limits don't apply or can't be read, such as for an API key.
 */
export interface PlanLimits {
  available: boolean;
  fiveHour: PlanLimitWindow | null;
  weekly: PlanLimitWindow | null;
}

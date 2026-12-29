import type { LimitStop } from "./limit-stop";

/** Where the office stops in each of the plan's windows. */
export interface LimitStops {
  fiveHour: LimitStop;
  weekly: LimitStop;
}

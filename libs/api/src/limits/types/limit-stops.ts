import type { FullHours } from "./full-hours";
import type { LimitStop } from "./limit-stop";

/** Where the office stops in each of the plan's windows, and when the 5-hour one may be used up. */
export interface LimitStops {
  fiveHour: LimitStop;
  weekly: LimitStop;
  fullHours: FullHours;
}

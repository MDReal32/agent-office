import type { StopHold } from "./stop-hold";

export interface StopChoice {
  stopAt: number;
  hold: StopHold;
}

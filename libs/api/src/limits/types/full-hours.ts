import type { FullHoursChoice } from "./full-hours-choice";

/** The hours of full use as they are set, whether it is that time now, and the time zone they are told in. */
export interface FullHours extends FullHoursChoice {
  areOn: boolean;
  timeZone: string;
}

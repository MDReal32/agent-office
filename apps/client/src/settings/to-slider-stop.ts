import { HIGHEST_STOP, LOWEST_STOP } from "@agent-office/api";

/** The slider's nearest place for a stop, since the one in `office.yml` may lie outside its range. */
export const toSliderStop = (stopAt: number) => Math.min(Math.max(stopAt, LOWEST_STOP), HIGHEST_STOP);

import { HIGHEST_STOP, LOWEST_STOP } from "@agent-office/api";

/** The nearest stop that may be chosen. The slider's scale and `office.yml` both go below the lowest one. */
export const toAllowedStop = (stopAt: number) => Math.min(Math.max(stopAt, LOWEST_STOP), HIGHEST_STOP);

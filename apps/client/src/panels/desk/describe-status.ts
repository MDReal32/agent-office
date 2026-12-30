import type { DeskStatus } from "../../office-state/types/desk-status";
import { STATUS_LABEL } from "../const";
import { formatElapsed } from "./format-elapsed";

/**
 * What somebody is doing and for how long, such as `Working for 5 min`, or without the time when the
 * office doesn't know it. Work that ended says when.
 */
export const describeStatus = (status: DeskStatus, since: string | null, now?: number, locale?: string) => {
  const label = STATUS_LABEL[status];
  if (!since) {
    return label;
  }
  const elapsed = formatElapsed(since, now, locale);
  if (status === "idle" || status === "working") {
    return elapsed ? `${label} for ${elapsed}` : `${label} since just now`;
  }

  return elapsed ? `${label} ${elapsed} ago` : `${label} just now`;
};

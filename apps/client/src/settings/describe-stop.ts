import { HIGHEST_STOP, type LimitStop } from "@agent-office/api";

import { DEVICE_LOCALE } from "../locale/device-locale";
import { formatPercent } from "../locale/format-percent";

const MOMENT = {
  weekday: "long",
  day: "numeric",
  month: "long",
  hour: "2-digit",
  minute: "2-digit"
} satisfies Intl.DateTimeFormatOptions;

/**
 * Where the office stops in one window now, and for how long that holds.
 */
export const describeStop = (stop: LimitStop, locale = DEVICE_LOCALE) => {
  const newJobs = `The office takes no new jobs from ${formatPercent(stop.noNewJobsAt, locale)}`;
  const stops =
    stop.stopAt === HIGHEST_STOP
      ? `${newJobs}. What it began goes on until the limit is used up, so agents may have to stop in the middle of a task.`
      : `${newJobs}, lets its agents finish from ${formatPercent(stop.stopAt, locale)}, and makes them save and pause at ${formatPercent(stop.pauseAt, locale)}.`;
  if (!stop.isChosen) {
    return `${stops} That is the usual.`;
  }
  if (!stop.until && stop.hold !== "next-reset") {
    return `${stops} That holds until you change it.`;
  }
  const end = stop.until ? new Date(stop.until).toLocaleString(locale, MOMENT) : "this limit's next reset";

  return `${stops} That holds until ${end}, then ${formatPercent(stop.usualStopAt, locale)} counts again.`;
};

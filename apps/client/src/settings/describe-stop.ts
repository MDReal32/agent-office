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
  const stops =
    stop.stopAt === HIGHEST_STOP
      ? "The office works until the limit is used up, so agents may have to stop in the middle of a task."
      : `The office starts nothing new from ${formatPercent(stop.stopAt, locale)} and pauses at ${formatPercent(stop.pauseAt, locale)}.`;
  if (!stop.isChosen) {
    return `${stops} That is the usual.`;
  }
  if (!stop.until) {
    return `${stops} That holds until you change it.`;
  }

  return `${stops} That holds until ${new Date(stop.until).toLocaleString(locale, MOMENT)}, then ${formatPercent(stop.usualStopAt, locale)} counts again.`;
};

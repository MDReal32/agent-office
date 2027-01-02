import { DEVICE_LOCALE } from "../../locale/device-locale";

const TIME = { hour: "2-digit", minute: "2-digit" } satisfies Intl.DateTimeFormatOptions;

/**
 * When a limit's window starts again, in the visitor's own time and as their language writes it: the
 * time alone when it is today, with the weekday when it is a later day.
 */
export const formatResetTime = (resetsAt: string, now: Date, locale = DEVICE_LOCALE) => {
  const reset = new Date(resetsAt);
  const isToday = reset.toDateString() === now.toDateString();

  return isToday ? reset.toLocaleTimeString(locale, TIME) : reset.toLocaleString(locale, { ...TIME, weekday: "short" });
};

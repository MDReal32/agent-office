import { DEVICE_LOCALE } from "../../locale/device-locale";

const MINUTE = 60_000;
const HOUR = 60 * MINUTE;
const DAY = 24 * HOUR;

const inUnits = (count: number, unit: "minute" | "hour" | "day", locale: string) =>
  Math.floor(count).toLocaleString(locale, { style: "unit", unit, unitDisplay: "short" });

/**
 * How long ago `since` was, in its largest unit alone, or null within the first minute.
 */
export const formatElapsed = (since: string, now = Date.now(), locale = DEVICE_LOCALE) => {
  const elapsed = now - Date.parse(since);
  if (elapsed < MINUTE) {
    return null;
  }
  if (elapsed < HOUR) {
    return inUnits(elapsed / MINUTE, "minute", locale);
  }

  return elapsed < DAY ? inUnits(elapsed / HOUR, "hour", locale) : inUnits(elapsed / DAY, "day", locale);
};

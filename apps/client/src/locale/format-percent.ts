import { DEVICE_LOCALE } from "./device-locale";

/** A share from 0 to 100 as the visitor's language writes it, such as `42%`, `42 %` or `%42`. */
export const formatPercent = (percent: number, locale = DEVICE_LOCALE) =>
  (percent / 100).toLocaleString(locale, { style: "percent", maximumFractionDigits: 0 });

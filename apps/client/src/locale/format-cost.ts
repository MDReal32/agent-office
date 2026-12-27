import { DEVICE_LOCALE } from "./device-locale";

/** An amount in US dollars, which Claude is billed in, as the visitor's language writes it. */
export const formatCost = (dollars: number, locale = DEVICE_LOCALE) =>
  dollars.toLocaleString(locale, { style: "currency", currency: "USD", currencyDisplay: "narrowSymbol" });

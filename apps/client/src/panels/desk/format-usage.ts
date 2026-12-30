import type { WorkUsage } from "@agent-office/api";

import { DEVICE_LOCALE } from "../../locale/device-locale";

const SECONDS = { minimumFractionDigits: 1, maximumFractionDigits: 1 } satisfies Intl.NumberFormatOptions;

export const formatUsage = ({ totalTokens, toolUses, durationMs }: WorkUsage, locale = DEVICE_LOCALE) =>
  `${totalTokens.toLocaleString(locale)} tokens, ${toolUses.toLocaleString(locale)} tool uses, ${(durationMs / 1000).toLocaleString(locale, SECONDS)} s`;

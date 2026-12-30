import type { FullHours } from "@agent-office/api";

/**
 * What the hours of full use mean for the office now.
 */
export const describeFullHours = ({ enabled, from, to, areOn, timeZone }: FullHours) => {
  if (!enabled) {
    return "Off. When on, the office may use 100% of the 5-hour limit in these hours every day, whatever you set above.";
  }
  const hours = `Every day from ${from} to ${to} (${timeZone}) the office may use 100% of the 5-hour limit, whatever you set above.`;

  return areOn ? `${hours} That counts now.` : hours;
};

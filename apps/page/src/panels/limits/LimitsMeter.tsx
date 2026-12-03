import { LimitRow } from "./LimitRow";
import type { PlanLimitsReading } from "./types/plan-limits-reading";

/**
 * How much of the Claude plan's 5-hour and weekly limits the office's sessions have used.
 */
export const LimitsMeter = ({ limits, failed }: PlanLimitsReading) => {
  if (!limits) {
    return <p className="text-xs text-neutral-500">{failed ? "Plan limits can't be read" : "Reading plan limits…"}</p>;
  }
  if (!limits.available) {
    return <p className="text-xs text-neutral-500">Plan limits don't apply to this sign-in</p>;
  }

  return (
    <section aria-label="Plan limits" className="flex flex-col gap-1">
      <LimitRow label="5h" name="5-hour" window={limits.fiveHour} />
      <LimitRow label="7d" name="Weekly" window={limits.weekly} />
      {failed && <p className="text-xs text-amber-300">Last reading; the newest can't be read</p>}
    </section>
  );
};

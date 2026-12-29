import type { PlanLimitWindow } from "@agent-office/api";

import { formatPercent } from "../../locale/format-percent";
import { LIMIT_BAR_CLASS, LIMIT_PERCENT_CLASS } from "./const";
import { formatResetTime } from "./format-reset-time";
import { toLimitLevel } from "./to-limit-level";

interface LimitRowProps {
  label: string;
  name: string;
  window: PlanLimitWindow | null;
}

export const LimitRow = ({ label, name, window }: LimitRowProps) => {
  if (!window) {
    return (
      <div className="col-span-full flex items-center gap-2 text-neutral-500 text-xs">
        <span className="min-w-6 shrink-0 font-medium">{label}</span>
        <span>No reading</span>
      </div>
    );
  }

  const percent = Math.round(Math.min(100, Math.max(0, window.utilization)));
  const level = toLimitLevel(percent);
  const resets = window.resetsAt ? `resets ${formatResetTime(window.resetsAt, new Date())}` : null;

  return (
    <div className="col-span-full grid grid-cols-subgrid items-center text-xs">
      <span className="min-w-6 font-medium text-neutral-400">{label}</span>
      <span className="sr-only">{name} limit used:</span>
      <div aria-hidden className="h-1.5 overflow-hidden rounded-full bg-white/10">
        <div className={`h-full rounded-full ${LIMIT_BAR_CLASS[level]}`} style={{ width: `${percent}%` }} />
      </div>
      <span className={`min-w-9 whitespace-nowrap text-right tabular-nums ${LIMIT_PERCENT_CLASS[level]}`}>
        {formatPercent(percent)}
      </span>
      {resets && <span className="whitespace-nowrap text-neutral-500">{resets}</span>}
    </div>
  );
};

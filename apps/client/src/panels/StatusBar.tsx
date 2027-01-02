import type { ConnectionStatus } from "../connection/types/connection-status";
import { formatCost } from "../locale/format-cost";
import type { OfficeState } from "../office-state/types/office-state";
import { FLOATING_CARD_CLASS, PHASE_DOT_CLASS, PHASE_LABEL } from "./const";
import { LimitsMeter } from "./limits/LimitsMeter";
import type { PlanLimitsReading } from "./limits/types/plan-limits-reading";

interface StatusBarProps {
  status: ConnectionStatus;
  office: OfficeState | null;
  limits: PlanLimitsReading;
}

export const StatusBar = ({ status, office, limits }: StatusBarProps) => (
  <header
    className={`${FLOATING_CARD_CLASS} flex max-w-full flex-col gap-1 rounded-xl px-3 py-2 phone:shrink-0 phone:rounded-none phone:border-0 phone:bg-transparent phone:pt-0 phone:shadow-none beside:absolute beside:top-0 beside:left-0`}
  >
    <div className="flex items-center gap-3 text-sm phone:h-10 phone:pr-28 phone:group-has-data-setup-icon/card:pr-38">
      <h1 className="shrink-0 font-semibold text-neutral-100">Agent office</h1>
      <span className="flex min-w-0 items-center gap-1.5 text-neutral-300">
        <span className={`size-2 shrink-0 rounded-full ${PHASE_DOT_CLASS[status.phase]}`} />
        <span className="truncate">{PHASE_LABEL[status.phase]}</span>
      </span>
      {office?.costUsd != null && (
        <span className="text-neutral-400 phone:hidden" title="The SDK's estimate for the whole session so far">
          {formatCost(office.costUsd)}
        </span>
      )}
    </div>
    {status.detail && <p className="text-xs text-neutral-400">{status.detail}</p>}
    <LimitsMeter limits={limits.limits} failed={limits.failed} />
  </header>
);

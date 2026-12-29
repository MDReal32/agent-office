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
  onOpenSettings: () => void;
  onLeave: () => void;
}

export const StatusBar = ({ status, office, limits, onOpenSettings, onLeave }: StatusBarProps) => (
  <header className={`${FLOATING_CARD_CLASS} flex max-w-full flex-col gap-1 rounded-xl px-3 py-2`}>
    <div className="flex items-center gap-3 text-sm">
      <h1 className="font-semibold text-neutral-100">Agent office</h1>
      <span className="flex items-center gap-1.5 text-neutral-300">
        <span className={`size-2 rounded-full ${PHASE_DOT_CLASS[status.phase]}`} />
        {PHASE_LABEL[status.phase]}
      </span>
      {office?.costUsd != null && (
        <span className="text-neutral-400" title="The SDK's estimate for the whole session so far">
          {formatCost(office.costUsd)}
        </span>
      )}
      <button type="button" onClick={onOpenSettings} className="text-xs text-neutral-400 hover:text-neutral-100">
        Settings
      </button>
      <button type="button" onClick={onLeave} className="text-xs text-neutral-400 hover:text-neutral-100">
        Sign out
      </button>
    </div>
    {status.detail && <p className="text-xs text-neutral-400">{status.detail}</p>}
    <LimitsMeter limits={limits.limits} failed={limits.failed} />
  </header>
);

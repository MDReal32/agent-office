import type { ConnectionStatus } from "../connection/types/connection-status";
import type { OfficeState } from "../office-state/types/office-state";
import { PHASE_DOT_CLASS, PHASE_LABEL } from "./const";

interface StatusBarProps {
  status: ConnectionStatus;
  office: OfficeState | null;
  onLeave: () => void;
}

export const StatusBar = ({ status, office, onLeave }: StatusBarProps) => (
  <header className="flex flex-col gap-1 border-b border-slate-800 p-4">
    <div className="flex items-center justify-between gap-2">
      <h1 className="text-lg font-semibold">Agent office</h1>
      <button type="button" onClick={onLeave} className="text-xs text-slate-400 hover:text-slate-200">
        Sign out
      </button>
    </div>
    <div className="flex items-center gap-2 text-sm">
      <span className={`size-2 rounded-full ${PHASE_DOT_CLASS[status.phase]}`} />
      <span>{PHASE_LABEL[status.phase]}</span>
      {office?.costUsd != null && (
        <span className="ml-auto text-slate-400" title="The SDK's estimate for the whole session so far">
          ${office.costUsd.toFixed(2)} so far
        </span>
      )}
    </div>
    {status.detail && <p className="text-xs text-slate-400">{status.detail}</p>}
  </header>
);

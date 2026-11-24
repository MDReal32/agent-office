import type { DeskState } from "../office-state/types/desk-state";
import { formatOccupantName } from "../scene/format-occupant-name";
import { formatPersonName } from "../scene/format-person-name";
import { formatRoomName } from "../scene/format-room-name";
import { STATUS_LABEL } from "./const";
import { DetailRow } from "./DetailRow";
import { formatUsage } from "./format-usage";

interface DeskPanelProps {
  desk: DeskState;
  onClose: () => void;
}

export const DeskPanel = ({ desk, onClose }: DeskPanelProps) => (
  <section className="flex max-h-[45%] flex-col gap-3 overflow-y-auto border-b border-slate-800 p-4">
    <div className="flex items-start justify-between gap-2">
      <div>
        <h2 className="font-semibold">{formatPersonName(desk.occupant)}</h2>
        <p className="text-xs text-slate-400">
          {desk.occupant.person && `${formatOccupantName(desk.occupant)}, `}
          {formatRoomName(desk.occupant.roomId)}, {desk.occupant.kind}, {STATUS_LABEL[desk.status]}
        </p>
      </div>
      <button type="button" onClick={onClose} className="text-xs text-slate-400 hover:text-slate-200">
        Close
      </button>
    </div>
    <dl className="flex flex-col gap-3">
      {desk.assignment && <DetailRow label="Assignment">{desk.assignment}</DetailRow>}
      {desk.tool && <DetailRow label="Tool">{desk.tool}</DetailRow>}
      {desk.progress && <DetailRow label="Progress">{desk.progress}</DetailRow>}
      {desk.summary && <DetailRow label="Report">{desk.summary}</DetailRow>}
      {desk.usage && <DetailRow label="Usage">{formatUsage(desk.usage)}</DetailRow>}
      {desk.refusedTool && <DetailRow label="Last refused">{desk.refusedTool}</DetailRow>}
    </dl>
  </section>
);

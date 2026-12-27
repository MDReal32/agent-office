import type { DeskState } from "../office-state/types/desk-state";
import { formatOccupantName } from "../scene/format-occupant-name";
import { formatPersonName } from "../scene/format-person-name";
import { formatRoomName } from "../scene/format-room-name";
import { FLOATING_CARD_CLASS, STATUS_LABEL } from "./const";
import { DetailRow } from "./DetailRow";
import { formatUsage } from "./format-usage";

interface DeskPanelProps {
  desk: DeskState;
  onClose: () => void;
}

export const DeskPanel = ({ desk, onClose }: DeskPanelProps) => (
  <section
    className={`${FLOATING_CARD_CLASS} flex max-h-[min(45cqh,calc(100cqh-23.75rem))] beside:max-h-[min(45cqh,calc(100cqh-16.25rem))] min-h-0 w-full flex-col gap-3 overflow-y-auto p-4 beside:w-80`}
  >
    <div className="flex items-start justify-between gap-2">
      <div className="wrap-anywhere">
        <h2 className="font-semibold text-neutral-100">{formatPersonName(desk.occupant)}</h2>
        <p className="text-xs text-neutral-400">
          {desk.occupant.person && `${formatOccupantName(desk.occupant)}, `}
          {formatRoomName(desk.occupant.roomId)}, {desk.occupant.kind}, {STATUS_LABEL[desk.status]}
        </p>
        {desk.occupant.hiring && (
          <a
            href={desk.occupant.hiring.url}
            target="_blank"
            rel="noreferrer"
            className="text-xs text-sky-300 underline hover:text-sky-200"
          >
            Being hired in pull request #{desk.occupant.hiring.number}
          </a>
        )}
      </div>
      <button type="button" onClick={onClose} className="text-xs text-neutral-400 hover:text-neutral-100">
        Close
      </button>
    </div>
    <dl className="wrap-anywhere flex flex-col gap-3">
      {desk.assignment && <DetailRow label="Assignment">{desk.assignment}</DetailRow>}
      {desk.tool && <DetailRow label="Tool">{desk.tool}</DetailRow>}
      {desk.progress && <DetailRow label="Progress">{desk.progress}</DetailRow>}
      {desk.summary && <DetailRow label="Report">{desk.summary}</DetailRow>}
      {desk.usage && <DetailRow label="Usage">{formatUsage(desk.usage)}</DetailRow>}
      {desk.refusedTool && <DetailRow label="Last refused">{desk.refusedTool}</DetailRow>}
    </dl>
  </section>
);

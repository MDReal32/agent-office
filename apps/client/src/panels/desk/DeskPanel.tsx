import type { ChatEntry } from "../../office-state/types/chat-entry";
import type { DeskState } from "../../office-state/types/desk-state";
import { formatOccupantName } from "../../scene/format-occupant-name";
import { formatPersonName } from "../../scene/format-person-name";
import { formatRoomName } from "../../scene/format-room-name";
import type { OfficeSessionKeeper } from "../../session/session-keeper";
import { FLOATING_CARD_CLASS } from "../const";
import { PRIMARY_BUTTON_CLASS } from "../form/const";
import { DESK_DOT_CLASS } from "./const";
import { DeskFeatures } from "./DeskFeatures";
import { DetailRow } from "./DetailRow";
import { describeModel } from "./describe-model";
import { describeStatus } from "./describe-status";
import { findLastWords } from "./find-last-words";
import { formatTool } from "./format-tool";
import { formatUsage } from "./format-usage";
import { useDeskDetails } from "./use-desk-details";

interface DeskPanelProps {
  desk: DeskState;
  chat: ChatEntry[];
  keeper: OfficeSessionKeeper;
  onWrite: (() => void) | null;
  onClose: () => void;
}

/**
 * Who sits at the picked desk, what they are there for, what they do now or did last, and what they have to
 * think and work with. `onWrite` opens their chat, null for anyone who can't be written to.
 */
export const DeskPanel = ({ desk, chat, keeper, onWrite, onClose }: DeskPanelProps) => {
  const { occupant, status, present, assignment, summary } = desk;
  const { details, error } = useDeskDetails(keeper, occupant.id, `${status} ${assignment}`);
  const isPerson = occupant.kind === "person";
  const lastWords = summary ? null : findLastWords(chat, occupant.id);
  const isWorking = status === "working";
  const presence = present ? "In the office" : "Away";

  return (
    <section
      aria-label={formatPersonName(occupant)}
      className={`${FLOATING_CARD_CLASS} flex max-h-[min(45cqh,calc(100cqh-17.5rem))] beside:max-h-[min(60cqh,calc(100cqh-16.25rem))] min-h-0 w-full flex-col overflow-hidden beside:w-80`}
    >
      <div className="flex shrink-0 items-start justify-between gap-2 p-4 pb-3">
        <div className="wrap-anywhere flex flex-col gap-1">
          <h2 className="font-semibold text-neutral-100">{formatPersonName(occupant)}</h2>
          <p className="text-neutral-400 text-xs">
            {occupant.person && `${formatOccupantName(occupant)}, `}
            {formatRoomName(occupant.roomId)}
          </p>
          <p className="flex items-center gap-1.5 text-neutral-300 text-xs">
            <span
              aria-hidden="true"
              className={`size-2 shrink-0 rounded-full ${isPerson && present ? "bg-green-500" : DESK_DOT_CLASS[status]}`}
            />
            {isPerson ? presence : describeStatus(status, details?.since ?? null)}
          </p>
          {occupant.hiring && (
            <a
              href={occupant.hiring.url}
              target="_blank"
              rel="noreferrer"
              className="text-sky-300 text-xs underline hover:text-sky-200"
            >
              Being hired in pull request #{occupant.hiring.number}
            </a>
          )}
        </div>
        <button type="button" onClick={onClose} className="text-neutral-400 text-xs hover:text-neutral-100">
          Close
        </button>
      </div>
      <div className="wrap-anywhere min-h-0 overflow-y-auto px-4 pb-4">
        {details?.about && <p className="mb-3 line-clamp-4 text-neutral-300 text-sm">{details.about}</p>}
        <dl className="flex flex-col gap-3">
          {assignment && <DetailRow label={isWorking ? "Doing now" : "Did last"}>{assignment}</DetailRow>}
          {details && (details.model || details.tools) && (
            <DetailRow label="Thinks with">{describeModel(details)}</DetailRow>
          )}
          {desk.tool && (
            <DetailRow label="Tool">
              {formatTool(desk.tool)}
              {desk.toolDetail && <code className="mt-1 block text-neutral-400 text-xs">{desk.toolDetail}</code>}
            </DetailRow>
          )}
          {desk.browserPage && isWorking && <DetailRow label="In the browser">{desk.browserPage}</DetailRow>}
          {desk.progress && isWorking && <DetailRow label="Progress">{desk.progress}</DetailRow>}
          {summary && <DetailRow label="Report">{summary}</DetailRow>}
          {details?.features && (
            <DetailRow label="Open work">
              <DeskFeatures features={details.features} />
            </DetailRow>
          )}
          {lastWords && <DetailRow label="Said last">{lastWords}</DetailRow>}
          {desk.refusedTool && <DetailRow label="Last refused">{desk.refusedTool}</DetailRow>}
          {details?.tools && (
            <DetailRow label="Tools">{details.tools.length > 0 ? details.tools.join(", ") : "All of them"}</DetailRow>
          )}
          {desk.usage && <DetailRow label="Usage">{formatUsage(desk.usage)}</DetailRow>}
        </dl>
        {error && <p className="mt-3 text-red-400 text-xs">{error}</p>}
      </div>
      {onWrite && (
        <div className="shrink-0 border-white/10 border-t p-3">
          <button type="button" onClick={onWrite} className={`${PRIMARY_BUTTON_CLASS} w-full py-2`}>
            Write to {formatPersonName(occupant)}
          </button>
        </div>
      )}
    </section>
  );
};

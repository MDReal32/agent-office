import { useEffect, useMemo, useState } from "react";

import { postOfficeMessage } from "../connection/post-office-message";
import { useOfficeConnection } from "../connection/use-office-connection";
import { BriefDock } from "../panels/brief/BriefDock";
import { ChatPanel } from "../panels/ChatPanel";
import { CornerButtons } from "../panels/CornerButtons";
import { DeskPanel } from "../panels/DeskPanel";
import { DeskPicker } from "../panels/DeskPicker";
import { unsavedForms } from "../panels/form/unsaved-forms";
import { ChatImageLoaderContext } from "../panels/images/chat-image-loader-context";
import { createChatImageLoader } from "../panels/images/create-chat-image-loader";
import { usePlanLimits } from "../panels/limits/use-plan-limits";
import { listOpenProposals } from "../panels/roster/proposals/list-open-proposals";
import { useWaitingProposals } from "../panels/roster/proposals/use-waiting-proposals";
import { RosterDock } from "../panels/roster/RosterDock";
import { StatusBar } from "../panels/StatusBar";
import { WorkDock } from "../panels/work/WorkDock";
import { formatPersonName } from "../scene/format-person-name";
import { OfficeCanvas } from "../scene/OfficeCanvas";
import type { OfficeSessionKeeper } from "../session/session-keeper";
import { NO_PROPOSALS } from "./const";
import type { OfficeDock } from "./types/office-dock";

interface OfficePageProps {
  keeper: OfficeSessionKeeper;
  onOpenSettings: () => void;
}

/**
 * The office with its panels. A picked desk's panel and an open dock take turns, since on a small
 * screen only one of them fits above the chat; a closed dock keeps what was typed in it.
 */
export const OfficePage = ({ keeper, onOpenSettings }: OfficePageProps) => {
  const { office, status } = useOfficeConnection(keeper);
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [openDock, setOpenDock] = useState<OfficeDock | null>(null);
  const { waiting, finish } = useWaitingProposals(office ? listOpenProposals(office, keeper.superadmin) : NO_PROPOSALS);
  const proposal = waiting[0] ?? null;
  const proposer = proposal ? office?.desks.get(proposal.proposedBy)?.occupant : undefined;
  const newestProposalId = waiting.at(-1)?.id ?? null;

  useEffect(() => {
    if (newestProposalId) {
      setOpenDock("roster");
    }
  }, [newestProposalId]);
  const selectedDesk = selectedId ? office?.desks.get(selectedId) : undefined;
  const limits = usePlanLimits(keeper);
  const loadChatImage = useMemo(() => createChatImageLoader(keeper), [keeper]);

  const select = (occupantId: string | null) => {
    setSelectedId(occupantId);
    if (occupantId) {
      setOpenDock(null);
    }
  };

  const leave = () => {
    if (unsavedForms.size === 0 || window.confirm("Sign out? What you typed and didn't save will be lost.")) {
      keeper.end(null);
    }
  };

  return (
    <div className="@container-size relative min-h-0 flex-1 overflow-clip">
      <main className="absolute inset-0">
        {office ? (
          <OfficeCanvas office={office} selectedId={selectedId} onSelect={select} />
        ) : (
          <p className="flex h-full items-center justify-center text-neutral-400">Opening the office…</p>
        )}
      </main>
      <div className="pointer-events-none absolute inset-x-4 top-4 z-10 flex flex-col items-start gap-3">
        <div className={`relative max-w-full phone:w-full ${openDock ? "phone:invisible" : ""}`}>
          <StatusBar status={status} office={office} limits={limits} />
          {office && <DeskPicker office={office} selectedId={selectedId} onSelect={select} />}
        </div>
        <div className="flex max-h-[calc(100cqh-2rem)] min-h-0 flex-col items-end gap-3 self-end phone:w-full beside:absolute beside:top-0 beside:right-0">
          <div className="group/docks flex min-h-0 shrink-0 justify-end phone:absolute phone:top-0 phone:right-0 beside:flex-col beside:items-end beside:gap-3">
            <RosterDock
              keeper={keeper}
              open={openDock === "roster"}
              plannedRooms={office?.rooms ?? null}
              proposal={proposal}
              proposerName={proposer ? formatPersonName(proposer) : null}
              onProposalFinished={finish}
              onOpenChange={open => setOpenDock(open ? "roster" : null)}
            />
            <BriefDock
              keeper={keeper}
              open={openDock === "brief"}
              change={office?.briefChange ?? null}
              onOpenChange={open => setOpenDock(open ? "brief" : null)}
            />
            <WorkDock
              keeper={keeper}
              open={openDock === "work"}
              onOpenChange={open => setOpenDock(open ? "work" : null)}
            />
          </div>
          {selectedDesk && openDock === null && <DeskPanel desk={selectedDesk} onClose={() => setSelectedId(null)} />}
        </div>
      </div>
      <div className="pointer-events-none absolute inset-x-4 bottom-4 flex flex-col items-center gap-4">
        <div
          className={`self-start min-[50rem]:absolute min-[50rem]:bottom-0 min-[50rem]:left-0 ${openDock ? "phone:hidden" : ""}`}
        >
          <CornerButtons onOpenSettings={onOpenSettings} onLeave={leave} />
        </div>
        {office && (
          <ChatImageLoaderContext value={loadChatImage}>
            <ChatPanel
              office={office}
              onSend={(text, images, conversationId) => postOfficeMessage(keeper, text, images, conversationId)}
            />
          </ChatImageLoaderContext>
        )}
      </div>
    </div>
  );
};

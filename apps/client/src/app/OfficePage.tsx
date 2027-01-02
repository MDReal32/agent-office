import type { MessageImage } from "@agent-office/api";
import { useCallback, useEffect, useMemo, useRef, useState } from "react";

import { postOfficeMessage } from "../connection/post-office-message";
import { useOfficeConnection } from "../connection/use-office-connection";
import { isWritable } from "../office-state/is-writable";
import { BriefDock } from "../panels/brief/BriefDock";
import { ChatPanel } from "../panels/ChatPanel";
import { CornerButtons } from "../panels/CornerButtons";
import { ConnectionDialog } from "../panels/connection/ConnectionDialog";
import { useRepositoryConnection } from "../panels/connection/use-repository-connection";
import { DeskPicker } from "../panels/DeskPicker";
import { DeskPanel } from "../panels/desk/DeskPanel";
import { DisconnectionDialog } from "../panels/disconnection/DisconnectionDialog";
import { useRepositoryDisconnection } from "../panels/disconnection/use-repository-disconnection";
import {
  DOCK_GROUP_CLASS,
  STATUS_CARD_CLASS,
  STATUS_CARD_CLOSED_CLASS,
  STATUS_CARD_OPEN_CLASS
} from "../panels/dock/const";
import { unsavedForms } from "../panels/form/unsaved-forms";
import { ChatImageLoaderContext } from "../panels/images/chat-image-loader-context";
import { createChatImageLoader } from "../panels/images/create-chat-image-loader";
import { usePlanLimits } from "../panels/limits/use-plan-limits";
import { listOpenProposals } from "../panels/roster/proposals/list-open-proposals";
import { useWaitingProposals } from "../panels/roster/proposals/use-waiting-proposals";
import { RosterDock } from "../panels/roster/RosterDock";
import { StatusBar } from "../panels/StatusBar";
import type { ChatRequest } from "../panels/types/chat-request";
import { WorkDock } from "../panels/work/WorkDock";
import { formatPersonName } from "../scene/format-person-name";
import { OfficeCanvas } from "../scene/OfficeCanvas";
import type { OfficeSessionKeeper } from "../session/session-keeper";
import { buildDockStyle } from "./build-dock-style";
import { NO_PROPOSALS } from "./const";
import { useDockSwipe } from "./use-dock-swipe";
import { useDockView } from "./use-dock-view";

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
  const [chatRequest, setChatRequest] = useState<ChatRequest | null>(null);
  const { view, openDock } = useDockView();
  const docks = useRef<HTMLDivElement>(null);
  useDockSwipe(docks, view, openDock);
  const { waiting, finish } = useWaitingProposals(office ? listOpenProposals(office, keeper.superadmin) : NO_PROPOSALS);
  const proposal = waiting[0] ?? null;
  const proposer = proposal ? office?.desks.get(proposal.proposedBy)?.occupant : undefined;
  const newestProposalId = waiting.at(-1)?.id ?? null;

  useEffect(() => {
    if (newestProposalId) {
      openDock("roster");
    }
  }, [newestProposalId, openDock]);
  const selectedDesk = selectedId ? office?.desks.get(selectedId) : undefined;
  const limits = usePlanLimits(keeper);
  const { connection, error, accept, turnDown } = useRepositoryConnection(keeper, office?.connectionChange ?? null);
  const disconnectionChange = office?.disconnectionChange ?? null;
  const {
    disconnection,
    readFor: disconnectionReadFor,
    error: disconnectionError,
    accept: acceptDisconnection,
    turnDown: turnDownDisconnection
  } = useRepositoryDisconnection(keeper, disconnectionChange);
  const loadChatImage = useMemo(() => createChatImageLoader(keeper), [keeper]);

  const select = useCallback(
    (occupantId: string | null) => {
      setSelectedId(occupantId);
      if (occupantId) {
        openDock(null);
      }
    },
    [openDock]
  );

  const write = (occupantId: string) => {
    setSelectedId(null);
    setChatRequest({ conversationId: occupantId === office?.coordinator ? null : occupantId });
  };

  const send = useCallback(
    (text: string, images: MessageImage[], conversationId: string | null) =>
      postOfficeMessage(keeper, text, images, conversationId),
    [keeper]
  );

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
      <div className="pointer-events-none absolute inset-x-4 top-4 z-10 flex max-h-[calc(100cqh-2rem)] flex-col items-end gap-3">
        {office && <DeskPicker office={office} selectedId={selectedId} onSelect={select} />}
        <div className={`${STATUS_CARD_CLASS} ${view.open ? STATUS_CARD_OPEN_CLASS : STATUS_CARD_CLOSED_CLASS}`}>
          <StatusBar status={status} office={office} limits={limits} />
          <div ref={docks} className={DOCK_GROUP_CLASS} style={buildDockStyle(view)}>
            <RosterDock
              keeper={keeper}
              open={view.open === "roster"}
              plannedRooms={office?.rooms ?? null}
              proposal={proposal}
              proposerName={proposer ? formatPersonName(proposer) : null}
              onProposalFinished={finish}
              onOpenDock={openDock}
            />
            <BriefDock
              keeper={keeper}
              open={view.open === "brief"}
              change={office?.briefChange ?? null}
              onOpenDock={openDock}
            />
            <WorkDock keeper={keeper} open={view.open === "work"} onOpenDock={openDock} />
          </div>
        </div>
        {selectedDesk && view.open === null && (
          <DeskPanel
            key={selectedDesk.occupant.id}
            desk={selectedDesk}
            chat={office?.chat ?? []}
            keeper={keeper}
            onWrite={isWritable(selectedDesk.occupant) ? () => write(selectedDesk.occupant.id) : null}
            onClose={() => setSelectedId(null)}
          />
        )}
      </div>
      <div className="pointer-events-none absolute inset-x-4 bottom-4 flex flex-col items-center gap-4">
        <div className="self-start min-[50rem]:absolute min-[50rem]:bottom-0 min-[50rem]:left-0">
          <CornerButtons onOpenSettings={onOpenSettings} onLeave={leave} />
        </div>
        {office && (
          <ChatImageLoaderContext value={loadChatImage}>
            <ChatPanel office={office} request={chatRequest} onSend={send} />
          </ChatImageLoaderContext>
        )}
      </div>
      {connection && (
        <ConnectionDialog
          key={connection.id}
          connection={connection}
          error={error}
          onAccept={accept}
          onTurnDown={turnDown}
        />
      )}
      {disconnection && (
        <DisconnectionDialog
          key={disconnection.id}
          disconnection={disconnection}
          readFor={disconnectionReadFor}
          newestChange={disconnectionChange}
          error={disconnectionError}
          onAccept={acceptDisconnection}
          onTurnDown={turnDownDisconnection}
        />
      )}
    </div>
  );
};

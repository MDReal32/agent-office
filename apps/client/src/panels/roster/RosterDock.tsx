import type { AgentProposal, Room } from "@agent-office/api";
import { useState } from "react";

import type { OfficeSessionKeeper } from "../../session/session-keeper";
import { FLOATING_CARD_CLASS } from "../const";
import {
  DOCK_CONTENT_HIDDEN_CLASS,
  DOCK_CONTENT_SHOWN_CLASS,
  DOCK_OPEN_WIDTH_CLASS,
  DOCK_SIZE_TRANSITION_CLASS,
  DOCK_WIDE_WIDTH_CLASS
} from "./const";
import { RosterIcon } from "./RosterIcon";
import { RosterPanel } from "./RosterPanel";

interface RosterDockProps {
  keeper: OfficeSessionKeeper;
  open: boolean;
  plannedRooms: Room[] | null;
  proposal: AgentProposal | null;
  proposerName: string | null;
  onProposalFinished: (proposalId: string) => void;
  onOpenChange: (open: boolean) => void;
}

export const RosterDock = ({
  keeper,
  open,
  plannedRooms,
  proposal,
  proposerName,
  onProposalFinished,
  onOpenChange
}: RosterDockProps) => {
  const [wide, setWide] = useState(false);
  const openWidth = wide ? DOCK_WIDE_WIDTH_CLASS : DOCK_OPEN_WIDTH_CLASS;

  return (
    <section
      className={`${FLOATING_CARD_CLASS} ${DOCK_SIZE_TRANSITION_CLASS} relative min-h-10 shrink-0 overflow-hidden rounded-xl transition-[width] ${open ? openWidth : "w-10"}`}
    >
      <button
        type="button"
        onClick={() => onOpenChange(!open)}
        aria-label={open ? "Close rooms and agents" : "Rooms and agents"}
        aria-expanded={open}
        title={open ? "Close" : "Rooms and agents"}
        className={`absolute top-0 right-0 z-10 flex size-10 items-center justify-center rounded-xl transition-colors hover:text-neutral-100 ${open ? "text-neutral-100" : "text-neutral-300"}`}
      >
        <RosterIcon />
      </button>
      <div
        className={`${DOCK_SIZE_TRANSITION_CLASS} grid transition-[grid-template-rows] ${open ? "grid-rows-[1fr]" : "grid-rows-[0fr]"}`}
      >
        <div
          className={`${openWidth} min-h-0 transition-[opacity,visibility] ${open ? DOCK_CONTENT_SHOWN_CLASS : DOCK_CONTENT_HIDDEN_CLASS}`}
        >
          <RosterPanel
            keeper={keeper}
            open={open}
            plannedRooms={plannedRooms}
            proposal={proposal}
            proposerName={proposerName}
            onProposalFinished={onProposalFinished}
            onWideChange={setWide}
          />
        </div>
      </div>
    </section>
  );
};

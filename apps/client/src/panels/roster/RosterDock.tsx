import type { AgentProposal, Room } from "@agent-office/api";
import { memo, useState } from "react";

import type { OfficeSessionKeeper } from "../../session/session-keeper";
import { PanelDock } from "../dock/PanelDock";
import type { OfficeDock } from "../dock/types/office-dock";
import { RosterIcon } from "./RosterIcon";
import { RosterPanel } from "./RosterPanel";

interface RosterDockProps {
  keeper: OfficeSessionKeeper;
  open: boolean;
  plannedRooms: Room[] | null;
  proposal: AgentProposal | null;
  proposerName: string | null;
  onProposalFinished: (proposalId: string) => void;
  onOpenDock: (dock: OfficeDock | null) => void;
}

export const RosterDock = memo(({ open, onOpenDock, ...panel }: RosterDockProps) => {
  const [wide, setWide] = useState(false);

  return (
    <PanelDock
      dock="roster"
      name="Rooms and agents"
      icon={<RosterIcon />}
      open={open}
      wide={wide}
      onOpenChange={next => onOpenDock(next ? "roster" : null)}
    >
      <RosterPanel {...panel} open={open} onWideChange={setWide} />
    </PanelDock>
  );
});

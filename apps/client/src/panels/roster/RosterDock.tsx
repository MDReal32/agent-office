import type { AgentProposal, Room } from "@agent-office/api";
import { useState } from "react";

import type { OfficeSessionKeeper } from "../../session/session-keeper";
import { PanelDock } from "../dock/PanelDock";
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

export const RosterDock = ({ open, onOpenChange, ...panel }: RosterDockProps) => {
  const [wide, setWide] = useState(false);

  return (
    <PanelDock name="Rooms and agents" icon={<RosterIcon />} open={open} wide={wide} onOpenChange={onOpenChange}>
      <RosterPanel {...panel} open={open} onWideChange={setWide} />
    </PanelDock>
  );
};

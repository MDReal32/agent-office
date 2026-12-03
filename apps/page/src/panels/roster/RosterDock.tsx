import type { OfficeSessionKeeper } from "../../session/session-keeper";
import { FLOATING_CARD_CLASS } from "../const";
import { DOCK_AWAY_CLASS, DOCK_SHOWN_CLASS, DOCK_TRANSITION_CLASS } from "./const";
import { RosterIcon } from "./RosterIcon";
import { RosterPanel } from "./RosterPanel";

interface RosterDockProps {
  keeper: OfficeSessionKeeper;
  open: boolean;
  onOpenChange: (open: boolean) => void;
}

export const RosterDock = ({ keeper, open, onOpenChange }: RosterDockProps) => (
  <div className="relative size-10 shrink-0">
    <button
      type="button"
      onClick={() => onOpenChange(true)}
      aria-label="Rooms and agents"
      title="Rooms and agents"
      className={`${FLOATING_CARD_CLASS} ${DOCK_TRANSITION_CLASS} ${open ? DOCK_AWAY_CLASS : DOCK_SHOWN_CLASS} flex size-10 items-center justify-center rounded-xl text-neutral-300 hover:text-neutral-100`}
    >
      <RosterIcon />
    </button>
    <RosterPanel keeper={keeper} open={open} onClose={() => onOpenChange(false)} />
  </div>
);

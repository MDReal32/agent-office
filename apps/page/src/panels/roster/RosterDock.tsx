import type { OfficeSessionKeeper } from "../../session/session-keeper";
import { FLOATING_CARD_CLASS } from "../const";
import {
  DOCK_CONTENT_HIDDEN_CLASS,
  DOCK_CONTENT_SHOWN_CLASS,
  DOCK_OPEN_WIDTH_CLASS,
  DOCK_SIZE_TRANSITION_CLASS
} from "./const";
import { RosterIcon } from "./RosterIcon";
import { RosterPanel } from "./RosterPanel";

interface RosterDockProps {
  keeper: OfficeSessionKeeper;
  open: boolean;
  onOpenChange: (open: boolean) => void;
}

export const RosterDock = ({ keeper, open, onOpenChange }: RosterDockProps) => (
  <section
    className={`${FLOATING_CARD_CLASS} ${DOCK_SIZE_TRANSITION_CLASS} relative min-h-10 shrink-0 overflow-hidden rounded-xl transition-[width] ${open ? DOCK_OPEN_WIDTH_CLASS : "w-10"}`}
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
        className={`${DOCK_OPEN_WIDTH_CLASS} min-h-0 transition-[opacity,visibility] ${open ? DOCK_CONTENT_SHOWN_CLASS : DOCK_CONTENT_HIDDEN_CLASS}`}
      >
        <RosterPanel keeper={keeper} open={open} />
      </div>
    </div>
  </section>
);

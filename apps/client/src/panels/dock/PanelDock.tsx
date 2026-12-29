import type { ReactNode } from "react";

import { FLOATING_CARD_CLASS } from "../const";
import {
  DOCK_CONTENT_HIDDEN_CLASS,
  DOCK_CONTENT_SHOWN_CLASS,
  DOCK_ICON_PLACE_CLASS,
  DOCK_INDEX_CLASS,
  DOCK_OPEN_WIDTH_CLASS,
  DOCK_PHONE_PANEL_CLASS,
  DOCK_SIZE_TRANSITION_CLASS,
  DOCK_WIDE_WIDTH_CLASS
} from "./const";
import type { OfficeDock } from "./types/office-dock";

interface PanelDockProps {
  dock: OfficeDock;
  name: string;
  icon: ReactNode;
  open: boolean;
  wide: boolean;
  onOpenChange: (open: boolean) => void;
  children: ReactNode;
}

/**
 * An icon that grows into a card with a panel, or on a phone shows it in the status bar's card. Closing it
 * only hides the panel, which keeps what was typed in it.
 */
export const PanelDock = ({ dock, name, icon, open, wide, onOpenChange, children }: PanelDockProps) => {
  const openWidth = wide ? DOCK_WIDE_WIDTH_CLASS : DOCK_OPEN_WIDTH_CLASS;

  return (
    <section
      className={`${FLOATING_CARD_CLASS} ${DOCK_SIZE_TRANSITION_CLASS} ${DOCK_ICON_PLACE_CLASS} ${DOCK_INDEX_CLASS} phone:contents relative min-h-10 shrink-0 overflow-hidden rounded-xl transition-[width] ${open ? openWidth : "w-10"}`}
    >
      <button
        type="button"
        onClick={() => onOpenChange(!open)}
        aria-label={open ? `Close ${name.toLowerCase()}` : name}
        aria-expanded={open}
        title={open ? "Close" : name}
        className={`pointer-events-auto absolute top-0 right-0 z-10 flex size-10 items-center justify-center rounded-xl transition-colors hover:text-neutral-100 phone:right-(--dock-icon-place) phone:bg-clip-content phone:p-1 ${open ? "text-neutral-100 phone:bg-white/10" : "text-neutral-300"}`}
      >
        {icon}
      </button>
      <div
        data-dock-panel={dock}
        className={`${DOCK_SIZE_TRANSITION_CLASS} ${DOCK_PHONE_PANEL_CLASS} grid transition-[grid-template-rows] ${open ? "grid-rows-[1fr]" : "grid-rows-[0fr] phone:invisible"}`}
      >
        <div
          className={`${openWidth} min-h-0 beside:transition-[opacity,visibility] ${open ? DOCK_CONTENT_SHOWN_CLASS : DOCK_CONTENT_HIDDEN_CLASS}`}
        >
          {children}
        </div>
      </div>
    </section>
  );
};

import type { ProjectOverview } from "@agent-office/api";
import { createPortal } from "react-dom";

import { FLOATING_CARD_CLASS } from "../const";
import { DOCK_ICON_CLASS, DOCK_ICON_PLACE_CLASS } from "../dock/const";
import { SetupDialog } from "./SetupDialog";
import { SetupIcon } from "./SetupIcon";

interface SetupDockProps {
  projects: ProjectOverview[];
  open: boolean;
  onOpenChange: (open: boolean) => void;
}

/**
 * An icon beside the panels' for as long as a project isn't ready. Its window is outside the docks, so a
 * swipe in it doesn't move the panels.
 */
export const SetupDock = ({ projects, open, onOpenChange }: SetupDockProps) => {
  if (!open && projects.every(({ preparation }) => preparation.state === "done")) {
    return null;
  }

  return (
    <section
      data-setup-icon
      className={`${FLOATING_CARD_CLASS} ${DOCK_ICON_PLACE_CLASS} relative size-10 shrink-0 rounded-xl phone:contents`}
    >
      <button
        type="button"
        onClick={() => onOpenChange(true)}
        aria-label="Setup"
        aria-haspopup="dialog"
        title="Setup"
        className={`${DOCK_ICON_CLASS} text-sky-300`}
      >
        <SetupIcon />
      </button>
      {open && createPortal(<SetupDialog projects={projects} onClose={() => onOpenChange(false)} />, document.body)}
    </section>
  );
};

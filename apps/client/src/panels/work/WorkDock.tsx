import { memo, useState } from "react";

import type { OfficeSessionKeeper } from "../../session/session-keeper";
import { PanelDock } from "../dock/PanelDock";
import type { OfficeDock } from "../dock/types/office-dock";
import { SetupDock } from "../setup/SetupDock";
import { useWorkOverview } from "./use-work-overview";
import { WorkIcon } from "./WorkIcon";
import { WorkPanel } from "./WorkPanel";

interface WorkDockProps {
  keeper: OfficeSessionKeeper;
  open: boolean;
  onOpenDock: (dock: OfficeDock | null) => void;
}

/**
 * The office's own work, only where `office.yml` names projects for it, and until those are ready the
 * icon of their setup, last so that no panel changes its place when it goes.
 */
export const WorkDock = memo(({ keeper, open, onOpenDock }: WorkDockProps) => {
  const [isSetupOpen, setIsSetupOpen] = useState(false);
  const { overview, error } = useWorkOverview(keeper, open || isSetupOpen);
  if (!overview || overview.projects.length === 0) {
    return null;
  }

  return (
    <>
      <PanelDock
        dock="work"
        name="Work"
        icon={<WorkIcon />}
        open={open}
        wide={false}
        onOpenChange={next => onOpenDock(next ? "work" : null)}
      >
        <WorkPanel overview={overview} error={error} />
      </PanelDock>
      <SetupDock projects={overview.projects} open={isSetupOpen} onOpenChange={setIsSetupOpen} />
    </>
  );
});

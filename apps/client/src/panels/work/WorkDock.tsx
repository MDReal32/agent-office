import type { OfficeSessionKeeper } from "../../session/session-keeper";
import { PanelDock } from "../dock/PanelDock";
import { useWorkOverview } from "./use-work-overview";
import { WorkIcon } from "./WorkIcon";
import { WorkPanel } from "./WorkPanel";

interface WorkDockProps {
  keeper: OfficeSessionKeeper;
  open: boolean;
  onOpenChange: (open: boolean) => void;
}

/**
 * The office's own work, only where `office.yml` names projects for it.
 */
export const WorkDock = ({ keeper, open, onOpenChange }: WorkDockProps) => {
  const { overview, error } = useWorkOverview(keeper, open);
  if (!overview || overview.projects.length === 0) {
    return null;
  }

  return (
    <PanelDock name="Work" icon={<WorkIcon />} open={open} wide={false} onOpenChange={onOpenChange}>
      <WorkPanel overview={overview} error={error} />
    </PanelDock>
  );
};

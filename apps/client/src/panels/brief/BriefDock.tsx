import type { OfficeSessionKeeper } from "../../session/session-keeper";
import { PanelDock } from "../dock/PanelDock";
import { BriefIcon } from "./BriefIcon";
import { BriefPanel } from "./BriefPanel";

interface BriefDockProps {
  keeper: OfficeSessionKeeper;
  open: boolean;
  change: object | null;
  onOpenChange: (open: boolean) => void;
}

export const BriefDock = ({ keeper, open, change, onOpenChange }: BriefDockProps) => (
  <PanelDock name="Company brief" icon={<BriefIcon />} open={open} wide onOpenChange={onOpenChange}>
    <BriefPanel keeper={keeper} open={open} change={change} />
  </PanelDock>
);

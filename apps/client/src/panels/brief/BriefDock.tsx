import { memo } from "react";

import type { OfficeSessionKeeper } from "../../session/session-keeper";
import { PanelDock } from "../dock/PanelDock";
import type { OfficeDock } from "../dock/types/office-dock";
import { BriefIcon } from "./BriefIcon";
import { BriefPanel } from "./BriefPanel";

interface BriefDockProps {
  keeper: OfficeSessionKeeper;
  open: boolean;
  change: object | null;
  onOpenDock: (dock: OfficeDock | null) => void;
}

export const BriefDock = memo(({ keeper, open, change, onOpenDock }: BriefDockProps) => (
  <PanelDock
    dock="brief"
    name="Company brief"
    icon={<BriefIcon />}
    open={open}
    wide
    onOpenChange={next => onOpenDock(next ? "brief" : null)}
  >
    <BriefPanel keeper={keeper} open={open} change={change} />
  </PanelDock>
));

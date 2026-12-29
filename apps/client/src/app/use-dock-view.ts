import { useCallback, useState } from "react";

import type { OfficeDock } from "../panels/dock/types/office-dock";
import type { DockView } from "./types/dock-view";

export const useDockView = () => {
  const [view, setView] = useState<DockView>({ open: null, shown: "roster", isSwiping: false });
  const openDock = useCallback(
    (next: OfficeDock | null) =>
      setView(({ open, shown }) => ({
        open: next,
        shown: next ?? shown,
        isSwiping: open !== null && next !== null
      })),
    []
  );

  return { view, openDock };
};

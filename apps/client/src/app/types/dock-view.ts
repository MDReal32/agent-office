import type { OfficeDock } from "../../panels/dock/types/office-dock";

/**
 * Which dock is open, and which panel a phone shows in the status bar's card: the open one, or while the
 * card closes the last one. `isSwiping` is true when the panel took over from another one.
 */
export interface DockView {
  open: OfficeDock | null;
  shown: OfficeDock;
  isSwiping: boolean;
}

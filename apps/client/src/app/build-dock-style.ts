import type { CSSProperties } from "react";

import { DOCK_ORDER } from "./const";
import type { DockView } from "./types/dock-view";

/** Where the panels stand beside each other in a phone's card, and how long they take to get there. */
export const buildDockStyle = ({ shown, isSwiping }: DockView): CSSProperties & Record<`--${string}`, string> => ({
  "--dock-shown": String(DOCK_ORDER.indexOf(shown)),
  "--dock-swipe": isSwiping ? "300ms" : "0ms"
});

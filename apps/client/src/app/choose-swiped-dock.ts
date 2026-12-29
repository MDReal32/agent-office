import type { OfficeDock } from "../panels/dock/types/office-dock";
import type { DockSwipe } from "./types/dock-swipe";

const FAR_ENOUGH = 0.3;
const FAST_ENOUGH_PX_PER_MS = 0.3;

/**
 * Which panel a swipe lands on: the neighbour once it is a third of the way in or was flicked, unless the
 * finger went back at the end, and otherwise the one it began on.
 * `docks` are those there are, from left to right.
 */
export const chooseSwipedDock = (
  docks: OfficeDock[],
  shown: OfficeDock,
  { moved, speed, width }: DockSwipe
): OfficeDock => {
  const isFlick = Math.abs(speed) >= FAST_ENOUGH_PX_PER_MS;
  const goesOn = isFlick ? speed * moved > 0 : Math.abs(moved) >= width * FAR_ENOUGH;
  const neighbour = docks[docks.indexOf(shown) - Math.sign(moved)];

  return goesOn && neighbour ? neighbour : shown;
};

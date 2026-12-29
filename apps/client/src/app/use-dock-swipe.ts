import { type RefObject, useEffect } from "react";

import type { OfficeDock } from "../panels/dock/types/office-dock";
import { chooseSwipedDock } from "./choose-swiped-dock";
import { DOCK_ORDER } from "./const";
import type { DockView } from "./types/dock-view";
import { watchSidewaysSwipes } from "./watch-sideways-swipes";

/** How much of the finger's way an outer panel goes along when there is no other beside it. */
const EDGE_GIVE = 0.25;

/**
 * Lets a finger swipe between the panels in a phone's card. The panels follow it without React, which only
 * hears where the swipe lands.
 */
export const useDockSwipe = (
  group: RefObject<HTMLElement | null>,
  { open }: DockView,
  openDock: (dock: OfficeDock) => void
) => {
  useEffect(() => {
    const box = group.current;
    if (!box || !open) {
      return;
    }
    const listPanels = () => [...box.querySelectorAll<HTMLElement>("[data-dock-panel]")];
    let docks: OfficeDock[] = [];
    const listMoving = () => listPanels().filter((_, index) => Math.abs(index - docks.indexOf(open)) <= 1);

    return watchSidewaysSwipes(box, {
      canStart: () => {
        const present = new Set(listPanels().map(panel => panel.dataset.dockPanel));
        docks = DOCK_ORDER.filter(dock => present.has(dock));
        return getComputedStyle(box).getPropertyValue("--dock-swipes") !== "";
      },
      onMove: moved => {
        const hasNeighbour = docks[docks.indexOf(open) - Math.sign(moved)] !== undefined;
        const width = box.clientWidth;
        const followed = hasNeighbour ? Math.max(-width, Math.min(width, moved)) : moved * EDGE_GIVE;
        for (const panel of listMoving()) {
          panel.dataset.swiping = "";
          panel.style.transform = `translateX(${followed}px)`;
        }
      },
      onEnd: (moved, speed) => {
        for (const panel of listPanels()) {
          delete panel.dataset.swiping;
          panel.style.transform = "";
        }
        const next = chooseSwipedDock(docks, open, { moved, speed, width: box.clientWidth });
        if (next !== open) {
          openDock(next);
        }
      }
    });
  }, [group, open, openDock]);
};

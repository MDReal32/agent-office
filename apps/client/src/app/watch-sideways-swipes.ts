import { measureSwipeSpeed } from "./measure-swipe-speed";
import { scrollsSideways } from "./scrolls-sideways";
import type { SidewaysSwipe } from "./types/sideways-swipe";
import type { TouchMoment } from "./types/touch-moment";

/** How far a finger moves before it is clear which way it goes. */
const DIRECTION_PX = 6;

/**
 * Follows one finger that goes sideways over an element. A finger that goes up or down first is left to the
 * browser's own scrolling, and so is one on something that scrolls sideways itself, on selected text or in the
 * field being typed in. What is followed starts at zero once the way is clear, so nothing jumps to the finger.
 * Returns what stops it.
 */
export const watchSidewaysSwipes = (box: HTMLElement, { canStart, onMove, onEnd }: SidewaysSwipe) => {
  let moments: TouchMoment[] = [];
  let isSwiping = false;
  let movedUnseen = 0;

  const finish = (speed: number) => {
    const [first, last] = [moments[0], moments.at(-1)];
    moments = [];
    if (isSwiping && first && last) {
      isSwiping = false;
      onEnd(last.x - first.x, speed);
    }
  };
  const start = (event: TouchEvent) => {
    finish(0);
    const [touch] = event.touches;
    const touched = event.target;
    const isFree =
      touched instanceof Element &&
      touched !== document.activeElement &&
      document.getSelection()?.isCollapsed !== false &&
      !scrollsSideways(touched, box) &&
      canStart();
    if (touch && event.touches.length === 1 && isFree) {
      moments = [{ x: touch.clientX, y: touch.clientY, time: event.timeStamp }];
    }
  };
  const move = (event: TouchEvent) => {
    const [first] = moments;
    const [touch] = event.touches;
    if (!first || !touch) {
      return;
    }
    const moved = touch.clientX - first.x;
    const risen = Math.abs(touch.clientY - first.y);
    if (!isSwiping && Math.max(Math.abs(moved), risen) < DIRECTION_PX) {
      return;
    }
    if (!isSwiping && (risen >= Math.abs(moved) || !event.cancelable)) {
      moments = [];
      return;
    }
    if (!isSwiping) {
      isSwiping = true;
      movedUnseen = moved;
    }
    event.preventDefault();
    moments.push({ x: touch.clientX, y: touch.clientY, time: event.timeStamp });
    onMove(moved - movedUnseen);
  };
  const end = (event: TouchEvent) => finish(measureSwipeSpeed(moments, event.timeStamp));
  const cancel = () => {
    const [first] = moments;
    moments = first ? [first] : [];
    finish(0);
  };

  box.addEventListener("touchstart", start, { passive: true });
  box.addEventListener("touchmove", move, { passive: false });
  box.addEventListener("touchend", end);
  box.addEventListener("touchcancel", cancel);

  return () => {
    cancel();
    box.removeEventListener("touchstart", start);
    box.removeEventListener("touchmove", move);
    box.removeEventListener("touchend", end);
    box.removeEventListener("touchcancel", cancel);
  };
};

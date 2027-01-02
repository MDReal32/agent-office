import type { TouchMoment } from "./types/touch-moment";

const SPEED_WINDOW_MS = 50;
const STOPPED_AFTER_MS = 100;

/**
 * How fast a finger went sideways as it let go, in pixels per millisecond. Only its last moves count, and a
 * finger that stopped before it let go has no speed. A busy phone reports few moves, so there are always two.
 */
export const measureSwipeSpeed = (moments: TouchMoment[], letGoAt: number) => {
  const last = moments.at(-1);
  if (!last || letGoAt - last.time > STOPPED_AFTER_MS) {
    return 0;
  }
  const since = moments.slice(0, -1).find(({ time }) => last.time - time <= SPEED_WINDOW_MS) ?? moments.at(-2);

  return since && last.time > since.time ? (last.x - since.x) / (last.time - since.time) : 0;
};

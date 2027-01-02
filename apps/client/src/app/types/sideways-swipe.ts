/** A finger's move to the side: how far, in pixels, and at the end how fast, in pixels per millisecond. */
export interface SidewaysSwipe {
  canStart: () => boolean;
  onMove: (moved: number) => void;
  onEnd: (moved: number, speed: number) => void;
}

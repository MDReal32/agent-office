import { useThree } from "@react-three/fiber";
import { useEffect } from "react";

import { ANIMATION_FRAME_INTERVAL_MS } from "./const";

interface AnimationTickerProps {
  running: boolean;
}

/**
 * Asks the on-demand canvas for frames while something in the scene moves, at a steady rate, and for
 * one more frame when it stops so what moved settles back at rest.
 */
export const AnimationTicker = ({ running }: AnimationTickerProps) => {
  const invalidate = useThree(state => state.invalidate);

  useEffect(() => {
    if (!running) {
      invalidate();
      return;
    }

    const timer = setInterval(() => invalidate(), ANIMATION_FRAME_INTERVAL_MS);

    return () => clearInterval(timer);
  }, [running, invalidate]);

  return null;
};

import { type RefObject, useEffect } from "react";

/**
 * Calls `onOutside` when the pointer goes down anywhere but inside `container`, while `active`.
 */
export const useOutsidePointerDown = (
  container: RefObject<HTMLElement | null>,
  active: boolean,
  onOutside: () => void
) => {
  useEffect(() => {
    if (!active) {
      return;
    }

    const closeOutside = (event: PointerEvent) => {
      if (event.target instanceof Node && !container.current?.contains(event.target)) {
        onOutside();
      }
    };
    document.addEventListener("pointerdown", closeOutside);

    return () => document.removeEventListener("pointerdown", closeOutside);
  }, [container, active, onOutside]);
};

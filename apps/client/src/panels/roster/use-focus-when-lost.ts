import { type RefObject, useEffect } from "react";

/**
 * Focuses an element as it appears when nothing else has the focus, as after the button that brought
 * it has gone, so the keyboard carries on from there. Whoever is typing somewhere else keeps it.
 */
export const useFocusWhenLost = (element: RefObject<HTMLElement | null>) => {
  useEffect(() => {
    if (document.activeElement === document.body) {
      element.current?.focus({ preventScroll: true });
    }
  }, [element]);
};

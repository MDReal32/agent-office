import { type RefObject, useLayoutEffect, useState } from "react";

/**
 * How far below the top of its scroller's contents a list starts. What stands above the list may grow or
 * go at any time, so it is measured again with every scroll and whenever the scroller changes size.
 */
export const useScrollMargin = (list: RefObject<HTMLElement | null>, scroller: RefObject<HTMLElement | null>) => {
  const [margin, setMargin] = useState(0);

  useLayoutEffect(() => {
    const box = scroller.current;
    if (!box) {
      return;
    }
    const measure = () => {
      if (list.current) {
        const distance = list.current.getBoundingClientRect().top - box.getBoundingClientRect().top;
        setMargin(Math.round(distance + box.scrollTop));
      }
    };
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(box);
    box.addEventListener("scroll", measure, { passive: true });

    return () => {
      observer.disconnect();
      box.removeEventListener("scroll", measure);
    };
  }, [list, scroller]);

  return margin;
};

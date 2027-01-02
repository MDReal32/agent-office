import { type RefObject, useLayoutEffect, useState } from "react";

/**
 * How wide a list is and how far below the top of its scroller's contents it starts. What stands above the
 * list may grow or go at any time, so its start is looked up again with every scroll.
 */
export const useListPlace = (list: RefObject<HTMLElement | null>, scroller: RefObject<HTMLElement | null>) => {
  const [start, setStart] = useState(0);
  const [width, setWidth] = useState(0);

  useLayoutEffect(() => {
    const box = scroller.current;
    const own = list.current;
    if (!box || !own) {
      return;
    }
    const measure = () => {
      setStart(Math.round(own.getBoundingClientRect().top - box.getBoundingClientRect().top + box.scrollTop));
      setWidth(own.clientWidth);
    };
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(own);
    observer.observe(box);
    box.addEventListener("scroll", measure, { passive: true });

    return () => {
      observer.disconnect();
      box.removeEventListener("scroll", measure);
    };
  }, [list, scroller]);

  return { start, width };
};

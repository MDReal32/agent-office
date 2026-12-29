const SCROLLING = new Set(["auto", "scroll"]);

/** Whether something between a touched element and the box around it, such as a wide table, scrolls sideways itself. */
export const scrollsSideways = (touched: Element, box: Element): boolean => {
  for (let element: Element | null = touched; element && element !== box; element = element.parentElement) {
    if (element.scrollWidth > element.clientWidth && SCROLLING.has(getComputedStyle(element).overflowX)) {
      return true;
    }
  }
  return false;
};

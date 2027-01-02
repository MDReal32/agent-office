import { useState } from "react";

/**
 * The list as it was for as long as it holds the same items, so nothing that depends on it is worked out anew.
 */
export const useSameItems = <Item>(items: Item[]) => {
  const [kept, setKept] = useState(items);
  if (kept.length === items.length && kept.every((item, index) => item === items[index])) {
    return kept;
  }
  setKept(items);

  return items;
};

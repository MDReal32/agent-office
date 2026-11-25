import type { RowSlot } from "../types/row-slot";

/**
 * Widens every space in a row by the same amount, so together they fill `width` wall to wall.
 */
export const fillRow = (slots: RowSlot[], width: number) => {
  const spare = (width - slots.reduce((sum, slot) => sum + slot.width, 0)) / slots.length;
  return slots.map(slot => ({ ...slot, width: slot.width + spare }) satisfies RowSlot);
};

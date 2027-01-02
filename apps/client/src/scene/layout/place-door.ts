import { DOOR_CORNER_INSET, DOOR_WIDTH } from "../const";
import type { DoorOpening } from "../types/door-opening";

/**
 * Puts a space's door as near the middle of the floor, where the entrance is, as its hall wall allows:
 * on the middle line when the space spans it, otherwise in the corner nearest it.
 */
export const placeDoor = (centreX: number, width: number, rotation: number) => {
  const limit = width / 2 - DOOR_WIDTH / 2 - DOOR_CORNER_INSET;
  const towardEntrance = rotation === 0 ? -centreX : centreX;
  return { kind: "door", x: Math.min(limit, Math.max(-limit, towardEntrance)) } satisfies DoorOpening;
};

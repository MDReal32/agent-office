import { OPEN_FACILITIES } from "../const";
import type { FacilityLayout } from "../types/facility-layout";
import type { PlacedSpaces } from "../types/placed-spaces";
import type { RowSlot } from "../types/row-slot";
import type { SpaceFootprint } from "../types/space-footprint";
import { placeDoor } from "./place-door";
import { placeRoom } from "./place-room";

/**
 * Sets a row's spaces side by side from `left`, sharing their walls, each `depth` deep with its hall
 * side on `hallEdge`: a back-row space (rotation 0) stands behind that edge, a front-row space
 * (rotation π) in front of it. The kitchen and the reception stay open to the hall; every other space gets a door.
 */
export const placeRow = (slots: RowSlot[], left: number, hallEdge: number, depth: number, rotation: number) => {
  const placed = slots.map((slot, index) => {
    const x = left + slots.slice(0, index).reduce((sum, previous) => sum + previous.width, 0) + slot.width / 2;
    const footprint: SpaceFootprint = {
      x,
      z: rotation === 0 ? hallEdge - depth / 2 : hallEdge + depth / 2,
      width: slot.width,
      depth,
      rotation,
      opening:
        slot.facility && OPEN_FACILITIES.has(slot.facility) ? { kind: "open" } : placeDoor(x, slot.width, rotation)
    };
    return { slot, footprint };
  });

  return {
    rooms: placed.flatMap(({ slot, footprint }) => (slot.planned ? [placeRoom(slot.planned, footprint)] : [])),
    facilities: placed.flatMap(({ slot, footprint }) =>
      slot.facility ? [{ ...footprint, kind: slot.facility } satisfies FacilityLayout] : []
    )
  } satisfies PlacedSpaces;
};

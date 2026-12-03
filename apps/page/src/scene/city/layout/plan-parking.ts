import { CAR_COLORS, LOT_SETBACK, PARKING_AISLE, PARKING_BAY_DEPTH, PARKING_BAY_WIDTH } from "../const";
import type { CityBlock } from "../types/city-block";
import type { ParkingBay } from "../types/parking-bay";
import { cityNoise } from "./city-noise";

/**
 * Two rows of bays facing each other across an aisle through the middle of a block, about half of
 * them taken by a parked car.
 */
export const planParking = ({ column, row, x, z }: CityBlock, blockWidth: number) => {
  const perRow = Math.floor((blockWidth - 2 * LOT_SETBACK) / PARKING_BAY_WIDTH);
  const rowOffset = (PARKING_AISLE + PARKING_BAY_DEPTH) / 2;

  return [-1, 1].flatMap(side =>
    Array.from({ length: perRow }, (_, index) => {
      const salt = index + (side + 1) * perRow;
      const colorIndex = Math.floor(cityNoise(column, row, salt + 500) * CAR_COLORS.length);

      return {
        x: x + (index - (perRow - 1) / 2) * PARKING_BAY_WIDTH,
        z: z + side * rowOffset,
        rotation: side > 0 ? Math.PI : 0,
        car: cityNoise(column, row, salt + 100) < 0.55 ? (CAR_COLORS[colorIndex] ?? CAR_COLORS[0]) : null
      } satisfies ParkingBay;
    })
  );
};

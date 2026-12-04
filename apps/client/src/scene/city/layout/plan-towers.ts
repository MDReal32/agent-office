import { FACADE_COLORS, LOT_GAP, LOT_SETBACK, STOREY_HEIGHT, TOWER_HEIGHT_RANGE } from "../const";
import type { CityBlock } from "../types/city-block";
import type { TowerLot } from "../types/tower-lot";
import type { TowerRole } from "../types/tower-role";
import { cityNoise } from "./city-noise";

/**
 * Splits a block into two or three buildings side by side, set back from its edges, each with its own
 * width, depth, number of storeys and facade, the same on every visit.
 */
export const planTowers = (
  { column, row, x, z }: CityBlock,
  role: TowerRole,
  blockWidth: number,
  blockDepth: number
) => {
  const [lowest, highest] = TOWER_HEIGHT_RANGE[role];
  const count = 2 + Math.floor(cityNoise(column, row, 0) * 2);
  const weights = Array.from({ length: count }, (_, index) => 0.6 + cityNoise(column, row, index + 1));
  const total = weights.reduce((sum, weight) => sum + weight, 0);
  const usable = blockWidth - 2 * LOT_SETBACK - (count - 1) * LOT_GAP;

  return weights.map((weight, index) => {
    const width = (usable * weight) / total;
    const before = weights.slice(0, index).reduce((sum, previous) => sum + (usable * previous) / total + LOT_GAP, 0);
    const storeys = Math.max(
      2,
      Math.round((lowest + (highest - lowest) * cityNoise(column, row, index + 20)) / STOREY_HEIGHT)
    );
    const colorIndex = Math.floor(cityNoise(column, row, index + 30) * FACADE_COLORS.length);
    const height = storeys * STOREY_HEIGHT;

    return {
      x: x - blockWidth / 2 + LOT_SETBACK + before + width / 2,
      z,
      width,
      depth: blockDepth - 2 * LOT_SETBACK - cityNoise(column, row, index + 10) * 8,
      height,
      color: FACADE_COLORS[colorIndex] ?? FACADE_COLORS[0],
      glassy: height > 18 && cityNoise(column, row, index + 40) > 0.4
    } satisfies TowerLot;
  });
};

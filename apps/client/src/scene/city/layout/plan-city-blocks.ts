import { BLOCKS_OUT, STREET_WIDTH } from "../const";
import type { CityBlock } from "../types/city-block";
import { roleOfBlock } from "./role-of-block";

/**
 * The grid of blocks round the office's block, `BLOCKS_OUT` each way, every block the office block's
 * size and a street apart.
 */
export const planCityBlocks = (blockWidth: number, blockDepth: number) => {
  const span = Array.from({ length: 2 * BLOCKS_OUT + 1 }, (_, index) => index - BLOCKS_OUT);

  return span.flatMap(row =>
    span.map(
      column =>
        ({
          column,
          row,
          x: column * (blockWidth + STREET_WIDTH),
          z: row * (blockDepth + STREET_WIDTH),
          role: roleOfBlock(column, row)
        }) satisfies CityBlock
    )
  );
};

import { spreadAlong } from "./spread-along";

/**
 * Spots for trees along the back and both sides of a plaza `width` by `depth`, leaving its front, the
 * camera's side, open. The back corners belong to the back row alone.
 */
export const placeTrees = (width: number, depth: number) => {
  const back = spreadAlong(width).map(x => [x, 0, -depth / 2] as const);
  const sides = spreadAlong(depth)
    .slice(1)
    .flatMap(z => [[-width / 2, 0, z] as const, [width / 2, 0, z] as const]);

  return [...back, ...sides];
};

/**
 * Splits `count` into `groups` sizes that differ by at most one, larger ones first.
 */
export const splitEvenly = (count: number, groups: number) =>
  Array.from({ length: groups }, (_, index) => Math.floor(count / groups) + (index < count % groups ? 1 : 0));

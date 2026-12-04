/**
 * The centres of equal stretches, about `spacing` long, that fill a `length` centred on zero.
 */
export const spreadAlong = (length: number, spacing: number) => {
  const count = Math.max(1, Math.round(length / spacing));
  return Array.from({ length: count }, (_, index) => -length / 2 + (length / count) * (index + 0.5));
};

/**
 * A number in [0, 1) that looks random but is the same every time for the same arguments, so the
 * city comes out the same on every visit.
 */
export const cityNoise = (column: number, row: number, salt: number) => {
  const value = Math.sin(column * 12.9898 + row * 78.233 + salt * 37.719) * 43758.5453;
  return value - Math.floor(value);
};

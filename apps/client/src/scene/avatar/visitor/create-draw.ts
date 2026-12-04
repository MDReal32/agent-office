/**
 * Draws one choice after another from a single seed, each taking its share of the seed, so every
 * choice is fixed by the seed alone.
 */
export const createDraw = (seed: number) => {
  let remaining = seed;

  return <T>(choices: readonly T[]) => {
    const choice = choices[remaining % choices.length];
    remaining = Math.floor(remaining / choices.length);

    return choice;
  };
};

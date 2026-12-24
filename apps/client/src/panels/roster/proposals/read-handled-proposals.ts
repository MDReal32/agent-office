import { HANDLED_PROPOSALS_KEY } from "./const";
import { isTextList } from "./is-text-list";

/**
 * A stored value of another shape counts as none handled, so a proposal is shown again rather than
 * lost.
 */
export const readHandledProposals = () => {
  const stored = localStorage.getItem(HANDLED_PROPOSALS_KEY);
  if (!stored) {
    return [];
  }

  try {
    const handled: unknown = JSON.parse(stored);
    return isTextList(handled) ? handled : [];
  } catch (error) {
    if (error instanceof SyntaxError) {
      return [];
    }
    throw error;
  }
};

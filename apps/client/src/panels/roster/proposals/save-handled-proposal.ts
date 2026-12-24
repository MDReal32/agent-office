import { HANDLED_PROPOSALS_KEY, HANDLED_PROPOSALS_LIMIT } from "./const";
import { readHandledProposals } from "./read-handled-proposals";

/**
 * Remembers a proposal a founder saved or cancelled, for every tab of this browser, since the office
 * sends its proposals again to each page that connects. Returns every one remembered, the oldest
 * dropped past the limit.
 */
export const saveHandledProposal = (proposalId: string) => {
  const others = readHandledProposals().filter(id => id !== proposalId);
  const handled = [...others, proposalId].slice(-HANDLED_PROPOSALS_LIMIT);
  localStorage.setItem(HANDLED_PROPOSALS_KEY, JSON.stringify(handled));

  return handled;
};

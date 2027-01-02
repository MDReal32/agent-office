import type { OfficeState } from "../../../office-state/types/office-state";

/**
 * The proposals this person can save: a new agent until it has a desk, which it gets once anyone hires
 * it, and a change to a saved agent for the superadmin only.
 */
export const listOpenProposals = ({ agentProposals, desks }: OfficeState, superadmin: boolean) =>
  agentProposals.filter(({ existing, draft }) => (existing === null ? !desks.has(draft.agent.id) : superadmin));

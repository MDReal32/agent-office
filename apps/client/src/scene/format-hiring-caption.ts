import type { Occupant } from "@agent-office/api";

/**
 * The caption of an agent waiting for the pull request that hires it, null for anyone else.
 */
export const formatHiringCaption = ({ hiring }: Occupant) => (hiring ? `hiring · PR #${hiring.number}` : null);

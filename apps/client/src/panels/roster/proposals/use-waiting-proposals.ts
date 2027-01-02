import type { AgentProposal } from "@agent-office/api";
import { useCallback, useMemo, useState } from "react";

import { readHandledProposals } from "./read-handled-proposals";
import { saveHandledProposal } from "./save-handled-proposal";

/**
 * The proposals nobody has saved or cancelled in this browser yet, the oldest first, and `finish` to
 * take one off once its form closes.
 */
export const useWaitingProposals = (proposals: AgentProposal[]) => {
  const [handled, setHandled] = useState(readHandledProposals);
  const waiting = useMemo(() => proposals.filter(({ id }) => !handled.includes(id)), [proposals, handled]);
  const finish = useCallback((proposalId: string) => setHandled(saveHandledProposal(proposalId)), []);

  return { waiting, finish };
};

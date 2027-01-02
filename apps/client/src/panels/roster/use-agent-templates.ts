import { ROSTER_ROUTE, type RosterAgent } from "@agent-office/api";
import { useEffect, useState } from "react";

import { describeError } from "../../connection/describe-error";
import { requestOffice } from "../../connection/request-office";
import type { OfficeSessionKeeper } from "../../session/session-keeper";

/**
 * The office's agent templates, which stay the same while it runs, so they are read once.
 */
export const useAgentTemplates = (keeper: OfficeSessionKeeper) => {
  const [templates, setTemplates] = useState<RosterAgent[]>([]);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    const read = async () => {
      const response = await requestOffice(keeper, `${ROSTER_ROUTE}/templates`);
      const loaded: RosterAgent[] = await response.json();
      setTemplates(loaded);
    };
    read().catch(failure => setError(describeError(failure)));
  }, [keeper]);

  return { templates, error };
};

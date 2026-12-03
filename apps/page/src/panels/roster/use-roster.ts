import type { AgentDraftAnswer, AgentDraftRequest, Roster } from "@agent-office/api";
import { useCallback, useEffect, useState } from "react";

import { describeError } from "../../connection/describe-error";
import { requestRoster } from "../../connection/request-roster";
import type { OfficeSessionKeeper } from "../../session/session-keeper";

/**
 * The workspace's rooms and agents, read again each time the editor opens and after each change the
 * page sends. `change` rejects with the office's reason when it refuses one.
 */
export const useRoster = (keeper: OfficeSessionKeeper, open: boolean) => {
  const [roster, setRoster] = useState<Roster | null>(null);
  const [loadError, setLoadError] = useState<string | null>(null);

  const reload = useCallback(async () => {
    const response = await requestRoster(keeper, "");
    const loaded: Roster = await response.json();
    setRoster(loaded);
  }, [keeper]);

  useEffect(() => {
    if (!open) {
      return;
    }
    setLoadError(null);
    reload().catch(error => setLoadError(describeError(error)));
  }, [reload, open]);

  const change = useCallback(
    async (path: string, method: string, body?: unknown) => {
      await requestRoster(keeper, path, method, body);
      await reload();
    },
    [keeper, reload]
  );

  const draftAgent = useCallback(
    async (request: AgentDraftRequest) => {
      const response = await requestRoster(keeper, "/agent-drafts", "POST", request);
      const answer: AgentDraftAnswer = await response.json();
      return answer;
    },
    [keeper]
  );

  return { roster, loadError, change, draftAgent };
};

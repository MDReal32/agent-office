import {
  DISCONNECTION_ROUTE,
  type RepositoryDisconnection,
  type RepositoryDisconnectionAnswer
} from "@agent-office/api";
import { useCallback, useEffect, useState } from "react";

import { describeError } from "../../connection/describe-error";
import { requestOffice } from "../../connection/request-office";
import type { OfficeSessionKeeper } from "../../session/session-keeper";

/**
 * The repository the superadmin is asked to let go, read again whenever `change`, the office's newest word
 * on it, is another one. Nobody else is asked. What the office answers to a yes or a no isn't shown: only
 * a reading is, so an answer that comes late can't bring back a request that is gone.
 */
export const useRepositoryDisconnection = (keeper: OfficeSessionKeeper, change: object | null) => {
  const [disconnection, setDisconnection] = useState<RepositoryDisconnection | null>(null);
  const [error, setError] = useState<string | null>(null);
  const { superadmin } = keeper;

  useEffect(() => {
    if (!superadmin || !change) {
      return;
    }
    let replaced = false;
    const read = async () => {
      const response = await requestOffice(keeper, DISCONNECTION_ROUTE);
      const answer: RepositoryDisconnectionAnswer = await response.json();
      if (!replaced) {
        setDisconnection(answer.disconnection);
        setError(null);
      }
    };
    read().catch(failure => {
      if (!replaced) {
        setError(describeError(failure));
      }
    });
    return () => {
      replaced = true;
    };
  }, [keeper, superadmin, change]);

  const send = useCallback(
    async (route: string, method: string) => {
      setError(null);
      try {
        await requestOffice(keeper, route, method);
      } catch (failure) {
        setError(describeError(failure));
      }
    },
    [keeper]
  );
  const accept = useCallback((id: string) => send(`${DISCONNECTION_ROUTE}/${id}/accept`, "POST"), [send]);
  const turnDown = useCallback((id: string) => send(`${DISCONNECTION_ROUTE}/${id}`, "DELETE"), [send]);

  return { disconnection, error, accept, turnDown };
};

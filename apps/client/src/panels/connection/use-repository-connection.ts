import { CONNECTION_ROUTE, type RepositoryConnection, type RepositoryConnectionAnswer } from "@agent-office/api";
import { useCallback, useEffect, useState } from "react";

import { describeError } from "../../connection/describe-error";
import { requestOffice } from "../../connection/request-office";
import type { OfficeSessionKeeper } from "../../session/session-keeper";

/**
 * The repository the superadmin is asked about, read again whenever `change`, the office's newest word on
 * it, is another one. Nobody else is asked.
 */
export const useRepositoryConnection = (keeper: OfficeSessionKeeper, change: object | null) => {
  const [connection, setConnection] = useState<RepositoryConnection | null>(null);
  const [error, setError] = useState<string | null>(null);
  const { superadmin } = keeper;

  useEffect(() => {
    if (!superadmin || !change) {
      return;
    }
    let replaced = false;
    const read = async () => {
      const response = await requestOffice(keeper, CONNECTION_ROUTE);
      const answer: RepositoryConnectionAnswer = await response.json();
      if (!replaced) {
        setConnection(answer.connection);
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
  const accept = useCallback((id: string) => send(`${CONNECTION_ROUTE}/${id}/accept`, "POST"), [send]);
  const turnDown = useCallback((id: string) => send(`${CONNECTION_ROUTE}/${id}`, "DELETE"), [send]);

  return { connection, error, accept, turnDown };
};

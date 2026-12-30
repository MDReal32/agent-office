import { DESKS_ROUTE, type DeskDetails } from "@agent-office/api";
import { useEffect, useState } from "react";

import { describeError } from "../../connection/describe-error";
import { requestOffice } from "../../connection/request-office";
import { wait } from "../../connection/wait";
import type { OfficeSessionKeeper } from "../../session/session-keeper";
import { DETAILS_REFRESH_MS } from "./const";

/**
 * What the office tells of a desk, read again whenever `state` says that something changed there, and now and
 * then for as long as it is shown. A reading that fails keeps the last one.
 */
export const useDeskDetails = (keeper: OfficeSessionKeeper, deskId: string, state: string) => {
  const [details, setDetails] = useState<DeskDetails | null>(null);
  const [error, setError] = useState<string | null>(null);

  // biome-ignore lint/correctness/useExhaustiveDependencies: another state is what the desk is read again for
  useEffect(() => {
    const controller = new AbortController();
    const { signal } = controller;

    const read = async () => {
      const response = await requestOffice(keeper, `${DESKS_ROUTE}/${encodeURIComponent(deskId)}`);
      const loaded: DeskDetails = await response.json();
      if (!signal.aborted) {
        setDetails(loaded);
        setError(null);
      }
    };
    const poll = async () => {
      while (!signal.aborted) {
        await read().catch(failure => {
          if (!signal.aborted) {
            setError(describeError(failure));
          }
        });
        await wait(DETAILS_REFRESH_MS, signal);
      }
    };
    void poll();

    return () => controller.abort();
  }, [keeper, deskId, state]);

  return { details, error };
};

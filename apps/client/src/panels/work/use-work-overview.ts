import { WORK_ROUTE, type WorkOverview } from "@agent-office/api";
import { useEffect, useState } from "react";

import { describeError } from "../../connection/describe-error";
import { requestOffice } from "../../connection/request-office";
import { wait } from "../../connection/wait";
import type { OfficeSessionKeeper } from "../../session/session-keeper";
import { WORK_CLOSED_POLL_MS, WORK_OPEN_POLL_MS } from "./const";

/**
 * What the office works on by itself, read again and again and more often while the panel is open. A
 * reading that fails keeps the last one.
 */
export const useWorkOverview = (keeper: OfficeSessionKeeper, open: boolean) => {
  const [overview, setOverview] = useState<WorkOverview | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    const controller = new AbortController();
    const { signal } = controller;

    const read = async () => {
      const response = await requestOffice(keeper, WORK_ROUTE);
      const loaded: WorkOverview = await response.json();
      if (!signal.aborted) {
        setOverview(loaded);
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
        await wait(open ? WORK_OPEN_POLL_MS : WORK_CLOSED_POLL_MS, signal);
      }
    };
    void poll();

    return () => controller.abort();
  }, [keeper, open]);

  return { overview, error };
};

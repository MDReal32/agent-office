import type { PlanLimits } from "@example-org/office-api";
import { useEffect, useState } from "react";

import { fetchPlanLimits } from "../../connection/fetch-plan-limits";
import { wait } from "../../connection/wait";
import type { AdminSessionKeeper } from "../../session/admin-session-keeper";
import { PLAN_LIMITS_POLL_MS } from "./const";
import type { PlanLimitsReading } from "./types/plan-limits-reading";

/**
 * The plan's limits, read when the page opens and every minute after. A reading that fails keeps the
 * last one shown and marks it as failed until a later one gets through.
 */
export const usePlanLimits = (keeper: AdminSessionKeeper) => {
  const [limits, setLimits] = useState<PlanLimits | null>(null);
  const [failed, setFailed] = useState(false);

  useEffect(() => {
    const controller = new AbortController();
    const { signal } = controller;

    const poll = async () => {
      while (!signal.aborted) {
        await fetchPlanLimits(keeper, signal).then(
          read => {
            setLimits(read);
            setFailed(false);
          },
          () => setFailed(!signal.aborted)
        );
        await wait(PLAN_LIMITS_POLL_MS, signal);
      }
    };
    void poll();

    return () => controller.abort();
  }, [keeper]);

  return { limits, failed } satisfies PlanLimitsReading;
};

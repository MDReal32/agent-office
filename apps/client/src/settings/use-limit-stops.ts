import {
  FULL_HOURS_ROUTE,
  type FullHoursChoice,
  LIMIT_STOPS_ROUTE,
  type LimitStops,
  type LimitWindow,
  type StopChoice
} from "@agent-office/api";
import { useCallback, useEffect, useState } from "react";

import { describeError } from "../connection/describe-error";
import { requestOffice } from "../connection/request-office";
import type { OfficeSessionKeeper } from "../session/session-keeper";

/**
 * Where the office stops in the plan's windows, and how the superadmin changes it. No choice takes a
 * window back to its usual stop.
 */
export const useLimitStops = (keeper: OfficeSessionKeeper) => {
  const [stops, setStops] = useState<LimitStops | null>(null);
  const [error, setError] = useState<string | null>(null);

  const send = useCallback(
    async (route: string, method: string, choice?: StopChoice | FullHoursChoice) => {
      const response = await requestOffice(keeper, route, method, choice);
      const answered: LimitStops = await response.json();
      setStops(answered);
    },
    [keeper]
  );

  useEffect(() => {
    send(LIMIT_STOPS_ROUTE, "GET").catch(failure => setError(describeError(failure)));
  }, [send]);

  const choose = useCallback(
    (window: LimitWindow, choice: StopChoice | null) =>
      send(`${LIMIT_STOPS_ROUTE}/${window}`, choice ? "PUT" : "DELETE", choice ?? undefined),
    [send]
  );

  const chooseFullHours = useCallback((choice: FullHoursChoice) => send(FULL_HOURS_ROUTE, "PUT", choice), [send]);

  return { stops, error, choose, chooseFullHours };
};

import { useEffect, useReducer, useState } from "react";

import { reduceOfficeAction } from "../office-state/reduce-office-action";
import type { AdminSessionKeeper } from "../session/admin-session-keeper";
import { runOfficeConnection } from "./run-office-connection";
import type { ConnectionStatus } from "./types/connection-status";

export const useOfficeConnection = (keeper: AdminSessionKeeper) => {
  const [office, dispatch] = useReducer(reduceOfficeAction, null);
  const [status, setStatus] = useState<ConnectionStatus>({ phase: "connecting", detail: null });

  useEffect(() => {
    const controller = new AbortController();
    void runOfficeConnection(keeper, controller.signal, {
      onReset: floorPlan => dispatch({ kind: "reset", floorPlan }),
      onEvents: events => dispatch({ kind: "events", events }),
      onStatus: setStatus
    });
    return () => controller.abort();
  }, [keeper]);

  return { office, status };
};

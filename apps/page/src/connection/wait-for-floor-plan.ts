import type { AdminSessionKeeper } from "../session/admin-session-keeper";
import { RETRY_DELAY_MS } from "./const";
import { fetchFloorPlan } from "./fetch-floor-plan";
import { OfficeNotReadyError } from "./office-not-ready-error";
import type { ConnectionHandlers } from "./types/connection-handlers";
import { wait } from "./wait";

export const waitForFloorPlan = async (
  keeper: AdminSessionKeeper,
  signal: AbortSignal,
  onStatus: ConnectionHandlers["onStatus"]
) => {
  for (;;) {
    try {
      return await fetchFloorPlan(keeper, signal);
    } catch (error) {
      if (!(error instanceof OfficeNotReadyError)) {
        throw error;
      }
      onStatus({ phase: "starting", detail: error.message });
    }
    await wait(RETRY_DELAY_MS, signal);
  }
};

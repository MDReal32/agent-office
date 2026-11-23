import type { AdminSessionKeeper } from "../session/admin-session-keeper";
import { SignedOutError } from "../session/signed-out-error";
import { RETRY_DELAY_MS } from "./const";
import { describeError } from "./describe-error";
import { streamOfficeEvents } from "./stream-office-events";
import type { ConnectionHandlers } from "./types/connection-handlers";
import { wait } from "./wait";
import { waitForFloorPlan } from "./wait-for-floor-plan";

/**
 * Keeps the page connected until the signal aborts. Every connection starts again from the floor plan
 * and the replayed events, because the service numbers its events afresh on each connection and may
 * have restarted in between. An ended sign-in stops the loop instead of retrying.
 */
export const runOfficeConnection = async (
  keeper: AdminSessionKeeper,
  signal: AbortSignal,
  handlers: ConnectionHandlers
) => {
  while (!signal.aborted) {
    try {
      handlers.onStatus({ phase: "connecting", detail: null });
      const floorPlan = await waitForFloorPlan(keeper, signal, handlers.onStatus);
      handlers.onReset(floorPlan);
      handlers.onStatus({ phase: "live", detail: null });
      await streamOfficeEvents(keeper, signal, handlers.onEvents);
      handlers.onStatus({ phase: "reconnecting", detail: "The office closed the event stream." });
    } catch (error) {
      if (signal.aborted || error instanceof SignedOutError) {
        return;
      }
      handlers.onStatus({ phase: "reconnecting", detail: describeError(error) });
    }
    await wait(RETRY_DELAY_MS, signal);
  }
};

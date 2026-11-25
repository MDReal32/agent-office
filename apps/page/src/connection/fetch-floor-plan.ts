import type { FloorPlan } from "@example-org/office-api";

import type { OfficeSessionKeeper } from "../session/session-keeper";
import { assertResponseOk } from "./assert-response-ok";
import { fetchSignedIn } from "./fetch-signed-in";
import { OfficeNotReadyError } from "./office-not-ready-error";
import type { OfficeErrorBody } from "./types/office-error-body";

/**
 * The office answers 503 until PM's session has loaded. That is worth waiting out, so it rejects
 * with `OfficeNotReadyError` and the office's own reason.
 */
export const fetchFloorPlan = async (keeper: OfficeSessionKeeper, signal: AbortSignal) => {
  const response = await fetchSignedIn(keeper, "/floor-plan", { signal });
  if (response.status === 503) {
    const { message }: OfficeErrorBody = await response.json();
    throw new OfficeNotReadyError(message);
  }
  assertResponseOk(response);

  const floorPlan: FloorPlan = await response.json();
  return floorPlan;
};

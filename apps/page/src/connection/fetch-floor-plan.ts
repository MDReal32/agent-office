import type { FloorPlan } from "@example-org/office-api";

import type { AdminSessionKeeper } from "../session/admin-session-keeper";
import { assertResponseOk } from "./assert-response-ok";
import { fetchAsAdmin } from "./fetch-as-admin";
import { OfficeNotReadyError } from "./office-not-ready-error";
import type { OfficeErrorBody } from "./types/office-error-body";

/**
 * The office answers 503 until PM's session has loaded, and while the admin panel cannot confirm the
 * sign-in. Both are worth waiting out, so they reject with `OfficeNotReadyError` and the office's
 * own reason.
 */
export const fetchFloorPlan = async (keeper: AdminSessionKeeper, signal: AbortSignal) => {
  const response = await fetchAsAdmin(keeper, "/floor-plan", { signal });
  if (response.status === 503) {
    const { message }: OfficeErrorBody = await response.json();
    throw new OfficeNotReadyError(message);
  }
  assertResponseOk(response);

  const floorPlan: FloorPlan = await response.json();
  return floorPlan;
};

import type { PlanLimits } from "@example-org/office-api";

import type { AdminSessionKeeper } from "../session/admin-session-keeper";
import { assertResponseOk } from "./assert-response-ok";
import { fetchAsAdmin } from "./fetch-as-admin";

export const fetchPlanLimits = async (keeper: AdminSessionKeeper, signal: AbortSignal) => {
  const response = await fetchAsAdmin(keeper, "/limits", { signal });
  assertResponseOk(response);

  const limits: PlanLimits = await response.json();
  return limits;
};

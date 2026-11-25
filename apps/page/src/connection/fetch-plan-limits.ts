import type { PlanLimits } from "@example-org/office-api";

import type { OfficeSessionKeeper } from "../session/session-keeper";
import { assertResponseOk } from "./assert-response-ok";
import { fetchSignedIn } from "./fetch-signed-in";

export const fetchPlanLimits = async (keeper: OfficeSessionKeeper, signal: AbortSignal) => {
  const response = await fetchSignedIn(keeper, "/limits", { signal });
  assertResponseOk(response);

  const limits: PlanLimits = await response.json();
  return limits;
};

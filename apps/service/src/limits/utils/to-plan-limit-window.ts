import type { PlanLimitWindow } from "@example-org/office-api";

import type { UsageWindow } from "../types/usage-window";

export const toPlanLimitWindow = (window: UsageWindow | null | undefined) =>
  window && window.utilization !== null
    ? ({ utilization: window.utilization, resetsAt: window.resets_at } satisfies PlanLimitWindow)
    : null;

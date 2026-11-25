import type { PlanLimits } from "@example-org/office-api";

import type { AgentSession } from "../../session/types/agent-session";
import { UNAVAILABLE_PLAN_LIMITS } from "../const";
import { toPlanLimitWindow } from "./to-plan-limit-window";

type PlanUsage = Awaited<ReturnType<AgentSession["usage_EXPERIMENTAL_MAY_CHANGE_DO_NOT_RELY_ON_THIS_API_YET"]>>;

export const toPlanLimits = ({ rate_limits_available, rate_limits }: PlanUsage) => {
  if (!rate_limits_available || !rate_limits) {
    return UNAVAILABLE_PLAN_LIMITS satisfies PlanLimits;
  }

  return {
    available: true,
    fiveHour: toPlanLimitWindow(rate_limits.five_hour),
    weekly: toPlanLimitWindow(rate_limits.seven_day)
  } satisfies PlanLimits;
};

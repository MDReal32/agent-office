import type { PlanLimits } from "@example-org/office-api";

/**
 * The plan's limits as the page last read them, null before the first reading gets through, and
 * whether the latest reading failed.
 */
export interface PlanLimitsReading {
  limits: PlanLimits | null;
  failed: boolean;
}

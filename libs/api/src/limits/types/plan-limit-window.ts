/**
 * One of the Claude plan's usage windows: how much of it is used, as a percentage from 0 to 100, and
 * when it starts again, as an ISO 8601 time, or null when Claude does not say.
 */
export interface PlanLimitWindow {
  utilization: number;
  resetsAt: string | null;
}

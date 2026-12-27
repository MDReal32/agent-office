import type { FeatureState } from "./feature-state";

export interface FeatureOverview {
  id: number;
  project: string;
  title: string;
  planLine: string;
  state: FeatureState;
  /** Why it is parked. */
  reason: string | null;
}

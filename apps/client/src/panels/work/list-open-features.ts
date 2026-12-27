import type { FeatureOverview } from "@agent-office/api";

import { OPEN_FEATURE_STATES } from "./const";

/**
 * A project's features that aren't over yet: what is in work first, and in each state the oldest first.
 */
export const listOpenFeatures = (features: FeatureOverview[], project: string) =>
  features
    .filter(feature => feature.project === project && OPEN_FEATURE_STATES.includes(feature.state))
    .sort(
      (one, other) =>
        OPEN_FEATURE_STATES.indexOf(one.state) - OPEN_FEATURE_STATES.indexOf(other.state) || one.id - other.id
    );

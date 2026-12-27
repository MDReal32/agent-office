import type { FeatureOverview, FeatureState } from "@agent-office/api";
import { describe, expect, it } from "vitest";

import { listOpenFeatures } from "./list-open-features";

const feature = (id: number, state: FeatureState, project = "shop"): FeatureOverview => ({
  id,
  project,
  title: `Feature ${id}`,
  planLine: "",
  state,
  reason: null
});

describe("listOpenFeatures", () => {
  it("shows a project's own open features, those in work first", () => {
    const features = [
      feature(1, "shipped"),
      feature(2, "queued"),
      feature(3, "released"),
      feature(4, "active"),
      feature(5, "active", "blog"),
      feature(6, "parked"),
      feature(7, "active"),
      feature(8, "cancelled")
    ];

    expect(listOpenFeatures(features, "shop").map(({ id }) => id)).toEqual([4, 7, 6, 2, 3]);
  });
});

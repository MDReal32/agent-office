import type { FacilityKind } from "./facility-kind";
import type { SpaceFootprint } from "./space-footprint";

export interface FacilityLayout extends SpaceFootprint {
  kind: FacilityKind;
}

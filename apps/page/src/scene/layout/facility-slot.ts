import { FACILITY_MIN_WIDTH } from "../const";
import type { FacilityKind } from "../types/facility-kind";
import type { RowSlot } from "../types/row-slot";

export const facilitySlot = (facility: FacilityKind) =>
  ({ width: FACILITY_MIN_WIDTH[facility], planned: null, facility }) satisfies RowSlot;

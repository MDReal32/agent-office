import type { OfficeEvent } from "@example-org/office-api";
import { OFFICE_EVENT } from "@example-org/office-api";

import type { Seating } from "../../floor-plan/types/seating";

/**
 * Puts an occupant's arrival before what they did, when they were only just given a desk.
 */
export const withArrival = ({ occupant, arrived }: Seating, events: OfficeEvent[]) =>
  arrived ? [{ type: OFFICE_EVENT.occupantArrived, occupant } satisfies OfficeEvent, ...events] : events;

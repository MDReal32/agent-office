import type { OfficeEvent } from "@agent-office/api";
import { OFFICE_EVENT } from "@agent-office/api";

import type { Seating } from "../../floor-plan/types/seating";

/**
 * Puts an occupant's arrival before what they did, when they were only just given a desk.
 */
export const withArrival = ({ occupant, arrived }: Seating, events: OfficeEvent[]) =>
  arrived ? [{ type: OFFICE_EVENT.occupantArrived, occupant } satisfies OfficeEvent, ...events] : events;

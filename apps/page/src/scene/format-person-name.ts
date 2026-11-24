import type { Occupant } from "@example-org/office-api";

import { formatOccupantName } from "./format-occupant-name";

/**
 * The name of the person an occupant is played as, such as `Aysel` for PM's coordinator, or the
 * occupant's own name for anyone without a person.
 */
export const formatPersonName = (occupant: Occupant) => occupant.person?.name ?? formatOccupantName(occupant);

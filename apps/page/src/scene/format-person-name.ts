import { formatOccupantName } from "./format-occupant-name";
import type { NamedOccupant } from "./types/named-occupant";

/**
 * The name of the person an occupant is played as, such as `Aysel` for PM's coordinator, or the
 * occupant's own name for anyone without a person.
 */
export const formatPersonName = (occupant: NamedOccupant) => occupant.person?.name ?? formatOccupantName(occupant);

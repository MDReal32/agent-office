import type { Occupant } from "@example-org/office-api";

import { ANONYMOUS_LOOK } from "./const";

/**
 * The look an occupant's person fixes, or the anonymous look in the desk's colour for anyone without
 * a person, so their figure still shows the desk's status as it did before.
 */
export const lookOfOccupant = ({ person }: Occupant, deskColor: string) =>
  person?.look ?? { ...ANONYMOUS_LOOK, top: deskColor };

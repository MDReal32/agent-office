import type { Occupant } from "@example-org/office-api";

import { formatDeskName } from "./format-desk-name";

/**
 * The main line of a desk's label: the person's name, or the desk's own name for anyone without one.
 */
export const formatDeskTitle = (occupant: Occupant) => occupant.person?.name ?? formatDeskName(occupant);

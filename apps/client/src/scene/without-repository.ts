import type { Occupant } from "@agent-office/api";

import { splitRepositoryId } from "./split-repository-id";

/**
 * An agent as its repository knows it, for where the repository is named already, such as on the sign
 * of its room.
 */
export const withoutRepository = (occupant: Occupant): Occupant => {
  if (!occupant.repository) {
    return occupant;
  }

  return {
    ...occupant,
    id: splitRepositoryId(occupant.id).ownId,
    roomId: splitRepositoryId(occupant.roomId).ownId,
    repository: undefined
  };
};

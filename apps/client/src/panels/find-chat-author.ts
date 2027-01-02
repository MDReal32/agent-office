import { FOUNDER_DESK_PREFIX } from "@agent-office/api";

import type { OfficeState } from "../office-state/types/office-state";
import type { NamedOccupant } from "../scene/types/named-occupant";

/**
 * Who said something in the chat: the occupant at their desk, or, for someone with no desk now, such
 * as after the office service restarted, the founder they signed in as.
 */
export const findChatAuthor = (office: OfficeState, actorId: string): NamedOccupant | undefined => {
  const desk = office.desks.get(actorId);
  if (desk) {
    return desk.occupant;
  }
  if (actorId.startsWith(FOUNDER_DESK_PREFIX)) {
    return { id: actorId, kind: "person", department: null, person: null };
  }

  return undefined;
};

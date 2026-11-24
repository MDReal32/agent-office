import { SESSION_DESK_PREFIX } from "@example-org/office-api";

import type { OfficeState } from "../office-state/types/office-state";
import type { NamedOccupant } from "../scene/types/named-occupant";

/**
 * Who said something in the chat: the occupant at their desk, or for a Claude Code session with no
 * desk now, such as one from before the office service restarted, the assistant.
 */
export const findChatAuthor = (office: OfficeState, actorId: string): NamedOccupant | undefined => {
  const desk = office.desks[actorId];
  if (desk) {
    return desk.occupant;
  }
  if (!actorId.startsWith(SESSION_DESK_PREFIX)) {
    return undefined;
  }

  return { id: actorId, kind: "agent", department: null, person: office.assistant };
};

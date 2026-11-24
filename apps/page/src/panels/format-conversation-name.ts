import { SESSION_DESK_PREFIX } from "@example-org/office-api";

import { formatPersonName } from "../scene/format-person-name";
import type { NamedOccupant } from "../scene/types/named-occupant";

/**
 * How the conversation picker names a conversation: `PM`, or for a Claude Code session outside the
 * office the person at its desk and the session, such as `Nurlan · 464ad7ab`.
 */
export const formatConversationName = (conversationId: string | null, desk: NamedOccupant | undefined) => {
  if (conversationId === null) {
    return "PM";
  }

  const sessionName = conversationId.slice(SESSION_DESK_PREFIX.length);
  return desk ? `${formatPersonName(desk)} · ${sessionName}` : sessionName;
};

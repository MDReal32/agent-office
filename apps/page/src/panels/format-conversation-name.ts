import { SESSION_DESK_PREFIX } from "@example-org/office-api";

import { formatOccupantName } from "../scene/format-occupant-name";
import { formatPersonName } from "../scene/format-person-name";
import type { NamedOccupant } from "../scene/types/named-occupant";

/**
 * How the conversation picker names a conversation: `PM`; for a Claude Code session outside the
 * office the person at its desk and the session, such as `Nurlan · 464ad7ab`; and for an agent the
 * founder writes to directly its person and role, such as `Elvin · DevOps engineer`.
 */
export const formatConversationName = (conversationId: string | null, desk: NamedOccupant | undefined) => {
  if (conversationId === null) {
    return "PM";
  }
  if (!conversationId.startsWith(SESSION_DESK_PREFIX)) {
    return desk?.person ? `${formatPersonName(desk)} · ${formatOccupantName(desk)}` : conversationId;
  }

  const sessionName = conversationId.slice(SESSION_DESK_PREFIX.length);
  return desk ? `${formatPersonName(desk)} · ${sessionName}` : sessionName;
};

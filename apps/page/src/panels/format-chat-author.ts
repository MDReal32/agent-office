import { type Occupant, SESSION_DESK_PREFIX } from "@example-org/office-api";

import { formatOccupantName } from "../scene/format-occupant-name";
import { formatPersonName } from "../scene/format-person-name";
import { CLAUDE_AUTHOR_NAME } from "./const";

/**
 * Who a chat message is from: `Claude` for a Claude Code session outside the office, the person's
 * name with their role for a department agent, and otherwise the occupant's own name.
 */
export const formatChatAuthor = (actorId: string, author: Occupant | undefined) => {
  if (actorId.startsWith(SESSION_DESK_PREFIX)) {
    return { name: CLAUDE_AUTHOR_NAME, role: null };
  }

  return {
    name: author ? formatPersonName(author) : actorId,
    role: author?.person ? formatOccupantName(author) : null
  };
};

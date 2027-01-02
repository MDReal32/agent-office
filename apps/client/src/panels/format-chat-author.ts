import { formatOccupantName } from "../scene/format-occupant-name";
import { formatPersonName } from "../scene/format-person-name";
import type { NamedOccupant } from "../scene/types/named-occupant";
import type { ChatAuthor } from "./types/chat-author";

/**
 * Who a chat message is from: the person's name with their role for anyone played by a person, such
 * as a department agent or the assistant at a session's desk, and otherwise the occupant's own name.
 */
export const formatChatAuthor = (actorId: string, author: NamedOccupant | undefined): ChatAuthor => ({
  name: author ? formatPersonName(author) : actorId,
  role: author?.person ? formatOccupantName(author) : null
});

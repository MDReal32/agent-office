import { SESSION_DESK_PREFIX } from "@example-org/office-api";

import type { OfficeState } from "./types/office-state";

/**
 * The conversations the chat can show: PM's first, then each Claude Code session's in the order it
 * first spoke, then any session at a desk that has said nothing yet. PM's is null, and a session's is
 * the id of its desk.
 */
export const listConversations = ({ chat, desks }: Pick<OfficeState, "chat" | "desks">) => [
  null,
  ...new Set([
    ...chat.flatMap(({ conversationId }) => (conversationId === null ? [] : [conversationId])),
    ...Object.keys(desks).filter(id => id.startsWith(SESSION_DESK_PREFIX))
  ])
];

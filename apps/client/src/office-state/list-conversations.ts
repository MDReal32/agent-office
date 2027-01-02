import { SESSION_DESK_PREFIX } from "@agent-office/api";

import type { Conversations } from "./types/conversations";
import type { OfficeState } from "./types/office-state";

/**
 * Everyone the chat can be opened with, whether or not they were written to before. An agent that has
 * no desk any more stays while its chat is kept. The Claude Code sessions outside the office are no one
 * to talk to, so they are seen at their desks alone.
 */
export const listConversations = ({
  chat,
  desks,
  coordinator
}: Pick<OfficeState, "chat" | "desks" | "coordinator">): Conversations => {
  const occupants = [...desks.values()].map(({ occupant }) => occupant);
  const coordinators = occupants.filter(({ id, coordination }) => coordination && id !== coordinator);
  const seated = occupants.filter(
    ({ id, kind, coordination }) => kind === "agent" && !coordination && id !== coordinator
  );
  const spoken = chat.flatMap(({ conversationId }) => (conversationId === null ? [] : [conversationId]));
  const coordinatorIds = coordinators.map(({ id }) => id);

  return {
    coordinators: [null, ...coordinatorIds],
    agents: [...new Set([...seated.map(({ id }) => id), ...spoken])].filter(
      id => !id.startsWith(SESSION_DESK_PREFIX) && !coordinatorIds.includes(id)
    )
  };
};

/**
 * Who runs a session's main thread, and the conversation it talks in: PM in PM's own chat, null, or a
 * department agent the founder wrote to directly, in a conversation named by the agent's id.
 */
export interface SessionLead {
  actorId: string;
  conversationId: string | null;
}

/**
 * Where a message to the office went: null for PM's chat, or the id of the agent it was handed to,
 * whose conversation the page then shows.
 */
export interface SendMessageResponse {
  conversationId: string | null;
}

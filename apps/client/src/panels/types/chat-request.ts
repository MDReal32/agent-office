/**
 * Asks the chat to open with somebody, null for the coordinator. Each one is another object, so the same
 * person can be asked for again.
 */
export interface ChatRequest {
  conversationId: string | null;
}

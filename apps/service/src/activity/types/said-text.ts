/**
 * The text a session last said in its current turn, by the id of the assistant message it came in,
 * or a null id when it was read back from the chat history, which keeps no message ids.
 */
export interface SaidText {
  messageId: string | null;
  text: string;
}

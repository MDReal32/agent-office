/**
 * The text a session last said between its tool calls, by the id of the assistant message it came in.
 */
export interface SaidText {
  messageId: string;
  text: string;
}

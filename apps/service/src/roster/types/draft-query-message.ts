/**
 * What drafting reads of the Agent SDK's messages: only the result, its outcome and its structured
 * output.
 */
export interface DraftQueryMessage {
  type: string;
  subtype?: string;
  structured_output?: unknown;
}

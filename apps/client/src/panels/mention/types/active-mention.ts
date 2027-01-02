/**
 * The `@` word the caret is in: where its `@` stands in the text, and what follows it so far.
 */
export interface ActiveMention {
  start: number;
  query: string;
}

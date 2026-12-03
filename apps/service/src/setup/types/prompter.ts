import type { Choice } from "./choice";

export interface Prompter {
  say(text: string): void;
  ask(question: string, defaultAnswer?: string): Promise<string>;
  /**
   * Reads an answer without showing it. Answers null for an empty answer when `hasSaved`, which keeps
   * the saved one.
   */
  askSecret(question: string, hasSaved: boolean): Promise<string | null>;
  choose<Value extends string>(question: string, choices: Choice<Value>[], defaultValue: Value): Promise<Value>;
}

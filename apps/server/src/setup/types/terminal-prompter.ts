import type { Prompter } from "./prompter";

export interface TerminalPrompter extends Prompter {
  close(): void;
}

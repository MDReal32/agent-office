import type { Prompter } from "../types/prompter";

/**
 * Asks for a secret until one is given, or Enter keeps `saved`.
 */
export const askRequiredSecret = async (
  prompter: Prompter,
  question: string,
  saved: string | undefined,
  missingMessage: string
) => {
  while (true) {
    const secret = await prompter.askSecret(question, Boolean(saved));
    if (secret === null && saved) {
      return saved;
    }

    if (secret) {
      return secret;
    }

    prompter.say(`  ${missingMessage}`);
  }
};

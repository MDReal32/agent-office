import type { z } from "zod";

import type { Prompter } from "../types/prompter";

/**
 * Asks until the answer passes `schema`, saying what is wrong with each one that doesn't.
 */
export const askValid = async <Schema extends z.ZodType<string, string>>(
  prompter: Prompter,
  question: string,
  defaultAnswer: string,
  schema: Schema
): Promise<z.output<Schema>> => {
  while (true) {
    const parsed = schema.safeParse(await prompter.ask(question, defaultAnswer));
    if (parsed.success) {
      return parsed.data;
    }

    prompter.say(`  ${parsed.error.issues.map(issue => issue.message).join("; ")}`);
  }
};

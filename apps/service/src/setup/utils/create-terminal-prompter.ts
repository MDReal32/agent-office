import type { Readable, Writable } from "node:stream";

import type { Choice } from "../types/choice";
import type { TerminalPrompter } from "../types/terminal-prompter";
import { createTerminalReader } from "./create-terminal-reader";
import { formatQuestion } from "./format-question";

const SAVED_SECRET_HINT = "Enter keeps the saved one";

export const createTerminalPrompter = (input: Readable, output: Writable): TerminalPrompter => {
  const reader = createTerminalReader(input, output);

  const say = (text: string) => {
    output.write(`${text}\n`);
  };

  const ask = async (question: string, defaultAnswer?: string) => {
    const answer = (await reader.readLine(formatQuestion(question, defaultAnswer), false)).trim();
    return answer || defaultAnswer || "";
  };

  const askSecret = async (question: string, hasSaved: boolean) => {
    const hint = hasSaved ? SAVED_SECRET_HINT : undefined;
    const answer = (await reader.readLine(formatQuestion(question, hint), true)).trim();
    if (!answer && hasSaved) {
      return null;
    }

    return answer;
  };

  const choose = async <Value extends string>(question: string, choices: Choice<Value>[], defaultValue: Value) => {
    choices.forEach((choice, index) => {
      say(`  ${index + 1}. ${choice.label}`);
    });
    const defaultNumber = String(choices.findIndex(choice => choice.value === defaultValue) + 1);

    while (true) {
      const picked = choices[Number(await ask(question, defaultNumber)) - 1];
      if (picked) {
        return picked.value;
      }

      say(`  Type a number from 1 to ${choices.length}.`);
    }
  };

  return { say, ask, askSecret, choose, close: reader.close };
};

import type { Choice } from "../types/choice";
import type { Prompter } from "../types/prompter";

/**
 * A prompter that answers each question with the next of `answers`, an empty one taking the default,
 * and keeps what setup said.
 */
export const createScriptedPrompter = (answers: string[]) => {
  const remaining = [...answers];
  const said: string[] = [];
  const next = (question: string) => {
    const answer = remaining.shift();
    if (answer === undefined) {
      throw new Error(`no answer left for "${question}"`);
    }

    return answer;
  };

  const prompter: Prompter = {
    say: text => {
      said.push(text);
    },
    ask: async (question, defaultAnswer) => next(question) || defaultAnswer || "",
    askSecret: async (question, hasSaved) => {
      const answer = next(question);
      return !answer && hasSaved ? null : answer;
    },
    choose: async <Value extends string>(question: string, choices: Choice<Value>[], defaultValue: Value) => {
      const answer = next(question);
      return choices.find(choice => choice.value === answer)?.value ?? defaultValue;
    }
  };

  return { prompter, said, remaining };
};

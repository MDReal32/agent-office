import type { BriefAnswer, BriefQuestion } from "@agent-office/api";

/**
 * The answers typed on the page that differ from the saved ones, of the questions the brief still asks.
 */
export const listChangedAnswers = (questions: BriefQuestion[], typed: ReadonlyMap<string, string>): BriefAnswer[] =>
  questions.flatMap(({ question, answer }) => {
    const text = typed.get(question)?.trim();

    return text === undefined || text === (answer ?? "") ? [] : [{ question, answer: text }];
  });

import type { BriefQuestion } from "@agent-office/api";
import { describe, expect, it } from "vitest";

import { listChangedAnswers } from "./list-changed-answers";

const ask = (question: string, answer: string | null): BriefQuestion => ({ question, why: "", guess: "", answer });

describe("listChangedAnswers", () => {
  it("sends only what was typed anew, trimmed", () => {
    const questions = [ask("Who pays?", null), ask("Which city?", "Baku"), ask("Which bank?", null)];
    const typed = new Map([
      ["Who pays?", " The shop "],
      ["Which city?", "Baku "]
    ]);

    expect(listChangedAnswers(questions, typed)).toEqual([{ question: "Who pays?", answer: "The shop" }]);
  });

  it("takes an answer back when its field was emptied", () => {
    expect(listChangedAnswers([ask("Which city?", "Baku")], new Map([["Which city?", ""]]))).toEqual([
      { question: "Which city?", answer: "" }
    ]);
  });

  it("leaves out a question the brief no longer asks", () => {
    expect(listChangedAnswers([], new Map([["Who pays?", "The shop"]]))).toEqual([]);
  });
});

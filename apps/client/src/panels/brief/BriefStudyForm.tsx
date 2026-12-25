import type { BriefAnswer, BriefQuestion } from "@agent-office/api";
import { useState } from "react";

import { PRIMARY_BUTTON_CLASS } from "../form/const";
import { useFormSubmit } from "../form/use-form-submit";
import { useUnsavedWarning } from "../form/use-unsaved-warning";
import { BriefQuestionField } from "./BriefQuestionField";
import { listChangedAnswers } from "./list-changed-answers";

interface BriefStudyFormProps {
  questions: BriefQuestion[];
  written: boolean;
  onStudy: (answers: BriefAnswer[]) => Promise<void>;
}

/**
 * Has the office study the company, with the answers to what the brief asks. The answers can wait: the
 * office goes by its own guesses until then.
 */
export const BriefStudyForm = ({ questions, written, onStudy }: BriefStudyFormProps) => {
  const [typed, setTyped] = useState<ReadonlyMap<string, string>>(new Map());
  const answers = listChangedAnswers(questions, typed);
  const { saving, error, submit } = useFormSubmit(() => onStudy(answers));
  useUnsavedWarning(answers.length > 0);
  const label = written ? "Study the company again" : "Study the company";

  return (
    <form onSubmit={submit} className="flex flex-col gap-4">
      {questions.length > 0 && (
        <>
          <h3 className="font-medium text-neutral-100 text-sm">What only you can answer</h3>
          {questions.map(question => (
            <BriefQuestionField
              key={question.question}
              question={question}
              answer={typed.get(question.question) ?? question.answer ?? ""}
              onAnswerChange={answer => setTyped(new Map(typed).set(question.question, answer))}
            />
          ))}
        </>
      )}
      {error && <p className="wrap-anywhere text-red-400 text-xs">{error}</p>}
      <div className="flex items-center justify-end gap-3">
        <p className="text-neutral-400 text-xs">It reads the whole workspace and the web, so it takes a while.</p>
        <button type="submit" disabled={saving} className={`${PRIMARY_BUTTON_CLASS} shrink-0`}>
          {answers.length > 0 ? "Send the answers and study again" : label}
        </button>
      </div>
    </form>
  );
};

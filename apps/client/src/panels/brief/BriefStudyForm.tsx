import type { BriefAnswer, BriefQuestion } from "@agent-office/api";

import { BUTTON_CLASS, PRIMARY_BUTTON_CLASS } from "../form/const";
import { useFormSubmit } from "../form/use-form-submit";
import { BriefQuestionField } from "./BriefQuestionField";

interface BriefStudyFormProps {
  questions: BriefQuestion[];
  typed: ReadonlyMap<string, string>;
  onTypedChange: (typed: ReadonlyMap<string, string>) => void;
  answers: BriefAnswer[];
  written: boolean;
  onStudy: (answers: BriefAnswer[]) => Promise<void>;
  onEdit: () => void;
}

/**
 * Has the office study the company, with the answers to what the brief asks. The answers can wait: the
 * office goes by its own guesses until then. The questions stay folded, so the brief below is near.
 */
export const BriefStudyForm = ({
  questions,
  typed,
  onTypedChange,
  answers,
  written,
  onStudy,
  onEdit
}: BriefStudyFormProps) => {
  const { saving, error, submit } = useFormSubmit(() => onStudy(answers));
  const unanswered = questions.filter(({ answer }) => answer === null).length;
  const label = written ? "Study the company again" : "Study the company";

  return (
    <form onSubmit={submit} className="flex flex-col gap-3">
      {questions.length > 0 && (
        <details className="rounded-xl border border-white/10 bg-neutral-800/60 p-3">
          <summary className="cursor-pointer font-medium text-neutral-100 text-sm">
            What only you can answer: {unanswered} of {questions.length} open
          </summary>
          <div className="mt-3 flex flex-col gap-4">
            {questions.map(question => (
              <BriefQuestionField
                key={question.question}
                question={question}
                answer={typed.get(question.question) ?? question.answer ?? ""}
                onAnswerChange={answer => onTypedChange(new Map(typed).set(question.question, answer))}
              />
            ))}
          </div>
        </details>
      )}
      {error && <p className="wrap-anywhere text-red-400 text-xs">{error}</p>}
      <p className="text-neutral-400 text-xs">A study reads the whole repository and the web, so it takes a while.</p>
      <div className="flex flex-wrap justify-end gap-2">
        <button type="button" onClick={onEdit} className={BUTTON_CLASS}>
          {written ? "Edit the text" : "Write it yourself"}
        </button>
        <button type="submit" disabled={saving} className={PRIMARY_BUTTON_CLASS}>
          {answers.length > 0 ? "Send the answers and study again" : label}
        </button>
      </div>
    </form>
  );
};

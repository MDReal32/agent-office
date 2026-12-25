import { BRIEF_ANSWER_MAX_LENGTH, type BriefQuestion } from "@agent-office/api";
import { useId } from "react";

import { FIELD_CLASS } from "../form/const";

interface BriefQuestionFieldProps {
  question: BriefQuestion;
  answer: string;
  onAnswerChange: (answer: string) => void;
}

export const BriefQuestionField = ({ question, answer, onAnswerChange }: BriefQuestionFieldProps) => {
  const fieldId = useId();
  const noteId = useId();

  return (
    <div className="flex flex-col gap-1">
      <label htmlFor={fieldId} className="wrap-anywhere text-neutral-100 text-sm">
        {question.question}
      </label>
      <p id={noteId} className="wrap-anywhere text-neutral-400 text-xs">
        {question.why} Until you answer, the office goes by: {question.guess}
      </p>
      <textarea
        id={fieldId}
        aria-describedby={noteId}
        value={answer}
        onChange={event => onAnswerChange(event.target.value)}
        rows={2}
        maxLength={BRIEF_ANSWER_MAX_LENGTH}
        className={FIELD_CLASS}
      />
    </div>
  );
};

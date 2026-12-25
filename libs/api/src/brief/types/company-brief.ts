import type { BriefQuestion } from "./brief-question";

/** The brief's text in Markdown, its questions, and what the last study changed in it. */
export interface CompanyBrief {
  text: string;
  questions: BriefQuestion[];
  changes: string | null;
}

import type { BriefStudyStep } from "./brief-study-step";

/** Whether the office is studying the company now, and why the last study failed if it did. */
export type BriefStudy =
  | { status: "idle" }
  | { status: "running"; step: BriefStudyStep }
  | { status: "failed"; reason: string };

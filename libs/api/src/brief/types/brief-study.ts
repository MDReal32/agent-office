import type { BriefStudyStep } from "./brief-study-step";

/**
 * Whether the office is studying a repository's company now, and why the last study failed if it did.
 * A study waits while another one runs or the plan's usage lets none start.
 */
export type BriefStudy =
  | { status: "idle" }
  | { status: "waiting" }
  | { status: "running"; step: BriefStudyStep }
  | { status: "failed"; reason: string };

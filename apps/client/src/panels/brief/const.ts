import type { BriefStudyStep } from "@agent-office/api";

export const STUDY_STEP_LABEL: Record<BriefStudyStep, string> = {
  reading: "Step 1 of 3: Claude is reading the repository…",
  researching: "Step 2 of 3: Claude is looking up the market, the rules and the competitors on the web…",
  writing: "Step 3 of 3: Claude is writing the brief…"
};

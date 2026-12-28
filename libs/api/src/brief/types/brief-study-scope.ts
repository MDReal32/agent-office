import type { BRIEF_STUDY_SCOPES } from "../const";

/** Which repositories to study at once: every one, or those without a brief. */
export type BriefStudyScope = (typeof BRIEF_STUDY_SCOPES)[number];

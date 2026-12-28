import type { BriefStudy } from "@agent-office/api";

import { STUDY_STEP_LABEL } from "./const";

interface BriefStudyStatusProps {
  study: BriefStudy;
}

export const BriefStudyStatus = ({ study }: BriefStudyStatusProps) => (
  <div role="status">
    {study.status === "running" && <p className="text-sky-300 text-sm">{STUDY_STEP_LABEL[study.step]}</p>}
    {study.status === "waiting" && (
      <p className="text-sky-300 text-sm">
        Waits for its turn: studies go one after another, and none starts while Claude's limit is nearly used up.
      </p>
    )}
    {study.status === "failed" && (
      <p className="wrap-anywhere text-red-400 text-sm">The last study failed: {study.reason}</p>
    )}
  </div>
);

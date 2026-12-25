import { useState } from "react";

import type { OfficeSessionKeeper } from "../../session/session-keeper";
import { DOCK_SCROLL_CLASS } from "../dock/const";
import { PanelHeader } from "../dock/PanelHeader";
import { BUTTON_CLASS } from "../form/const";
import { ChatMarkdown } from "../markdown/ChatMarkdown";
import { BriefStudyForm } from "./BriefStudyForm";
import { BriefStudyStatus } from "./BriefStudyStatus";
import { BriefTextForm } from "./BriefTextForm";
import { useCompanyBrief } from "./use-company-brief";

interface BriefPanelProps {
  keeper: OfficeSessionKeeper;
  open: boolean;
  change: object | null;
}

/**
 * What the office knows about the company, which every agent works by. The superadmin has it studied,
 * answers what the study couldn't find and corrects the text; everyone else reads it.
 */
export const BriefPanel = ({ keeper, open, change }: BriefPanelProps) => {
  const { overview, loadError, save, study } = useCompanyBrief(keeper, open, change);
  const [editing, setEditing] = useState(false);
  const brief = overview?.brief ?? null;
  const running = overview?.study.status === "running";
  const canChange = keeper.superadmin && overview !== null && !running;

  return (
    <div className={DOCK_SCROLL_CLASS}>
      <PanelHeader
        key={`${editing} ${running}`}
        title="Company brief"
        note="What every agent knows about the company: its customers, its money, its rules and what comes next."
      />
      {loadError && <p className="wrap-anywhere text-red-400 text-sm">{loadError}</p>}
      {!overview && !loadError && <p className="text-neutral-400 text-sm">Reading the brief…</p>}
      {overview && <BriefStudyStatus study={overview.study} />}
      {overview && !brief && !running && !editing && (
        <p className="text-neutral-300 text-sm">
          There is no brief yet. Claude writes it from the workspace, the project's history and the web, marks what is a
          fact and what a guess, and asks you once for what it can't find.
          {!keeper.superadmin && " Only the superadmin can start that."}
        </p>
      )}
      {editing ? (
        <BriefTextForm opened={brief?.text ?? null} onSave={save} onClose={() => setEditing(false)} />
      ) : (
        <>
          {brief?.changes && (
            <div className="rounded-xl border border-white/10 bg-neutral-800/60 p-3 text-neutral-300 text-sm">
              <h3 className="mb-1 font-medium text-neutral-100">What the last study changed</h3>
              <ChatMarkdown text={brief.changes} />
            </div>
          )}
          {canChange && <BriefStudyForm questions={brief?.questions ?? []} written={brief !== null} onStudy={study} />}
          {canChange && (
            <button type="button" onClick={() => setEditing(true)} className={`${BUTTON_CLASS} self-end`}>
              {brief ? "Edit the text" : "Write it yourself"}
            </button>
          )}
          {brief && (
            <div className="wrap-anywhere text-neutral-200 text-sm">
              <ChatMarkdown text={brief.text} />
            </div>
          )}
        </>
      )}
    </div>
  );
};

import type { BriefAnswer } from "@agent-office/api";
import { useRef, useState } from "react";

import type { OfficeSessionKeeper } from "../../session/session-keeper";
import { DOCK_SCROLL_CLASS } from "../dock/const";
import { PanelHeader } from "../dock/PanelHeader";
import { useUnsavedWarning } from "../form/use-unsaved-warning";
import { ChatMarkdown } from "../markdown/ChatMarkdown";
import { LongMarkdown } from "../markdown/LongMarkdown";
import { BriefRepositoryPicker } from "./BriefRepositoryPicker";
import { BriefStudyForm } from "./BriefStudyForm";
import { BriefStudyStatus } from "./BriefStudyStatus";
import { BriefTextForm } from "./BriefTextForm";
import { listChangedAnswers } from "./list-changed-answers";
import { useCompanyBrief } from "./use-company-brief";

interface BriefPanelProps {
  keeper: OfficeSessionKeeper;
  open: boolean;
  change: object | null;
}

/**
 * What the office knows about the company, which every agent works by. The superadmin has it studied,
 * answers what the study couldn't find and corrects the text; everyone else reads it. The
 * typed answers live here by repository, so they outlast the form while the text is edited, a study runs
 * or another repository is picked.
 */
export const BriefPanel = ({ keeper, open, change }: BriefPanelProps) => {
  const { overview, repositories, repository, loadError, pick, save, study, studyMany } = useCompanyBrief(
    keeper,
    open,
    change
  );
  const scroller = useRef<HTMLDivElement>(null);
  const [editing, setEditing] = useState(false);
  const [typedByRepository, setTypedByRepository] = useState<ReadonlyMap<string, ReadonlyMap<string, string>>>(
    new Map()
  );
  const brief = overview?.brief ?? null;
  const questions = brief?.questions ?? [];
  const typed = typedByRepository.get(repository ?? "") ?? new Map<string, string>();
  const answers = listChangedAnswers(questions, typed);
  const typedElsewhere = [...typedByRepository].some(([name, { size }]) => name !== repository && size > 0);
  useUnsavedWarning(answers.length > 0 || typedElsewhere);
  const running = overview?.study.status === "running";
  const canChange = keeper.superadmin && overview !== null && !running;

  const keepTyped = (changed: ReadonlyMap<string, string>) =>
    setTypedByRepository(new Map(typedByRepository).set(repository ?? "", changed));
  const sendAnswers = async (sent: BriefAnswer[]) => {
    await study(sent);
    keepTyped(new Map());
  };

  return (
    <div ref={scroller} className={DOCK_SCROLL_CLASS}>
      <PanelHeader
        key={`${editing} ${running}`}
        title="Company brief"
        note="What every agent knows about the company: its customers, its money, its rules and what comes next."
      />
      {repositories.length > 1 && !editing && (
        <BriefRepositoryPicker
          repositories={repositories}
          picked={repository}
          superadmin={keeper.superadmin}
          onPick={pick}
          onStudyMany={studyMany}
        />
      )}
      {loadError && <p className="wrap-anywhere text-red-400 text-sm">{loadError}</p>}
      {!overview && !loadError && <p className="text-neutral-400 text-sm">Reading the brief…</p>}
      {overview && <BriefStudyStatus study={overview.study} />}
      {overview && !brief && !running && !editing && (
        <p className="text-neutral-300 text-sm">
          There is no brief yet. Claude writes it from the repository, its history and the web, marks what is a fact and
          what a guess, and asks you once for what it can't find.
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
          {canChange && (
            <BriefStudyForm
              questions={questions}
              typed={typed}
              onTypedChange={keepTyped}
              answers={answers}
              written={brief !== null}
              onStudy={sendAnswers}
              onEdit={() => setEditing(true)}
            />
          )}
          {brief && (
            <div className="wrap-anywhere text-neutral-200 text-sm">
              <LongMarkdown text={brief.text} scroller={scroller} />
            </div>
          )}
        </>
      )}
    </div>
  );
};

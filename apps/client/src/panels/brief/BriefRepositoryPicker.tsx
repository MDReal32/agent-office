import type { BriefRepository, BriefStudyScope } from "@agent-office/api";

import { BUTTON_CLASS, FIELD_CLASS, LABEL_CLASS } from "../form/const";
import { useFormSubmit } from "../form/use-form-submit";
import { describeRepository } from "./describe-repository";

interface BriefRepositoryPickerProps {
  repositories: BriefRepository[];
  picked: string | null;
  superadmin: boolean;
  onPick: (repository: string) => void;
  onStudyMany: (scope: BriefStudyScope) => Promise<void>;
}

/**
 * Picks whose brief the panel shows, and has several repositories studied at once. Studying every one
 * again takes long and uses a lot of the plan, so it is asked for twice.
 */
export const BriefRepositoryPicker = ({
  repositories,
  picked,
  superadmin,
  onPick,
  onStudyMany
}: BriefRepositoryPickerProps) => {
  const missing = repositories.filter(({ written }) => !written).length;
  const someWritten = missing < repositories.length;
  const allUnderWay = repositories.every(({ study }) => study.status === "running" || study.status === "waiting");
  const all = useFormSubmit(async () => {
    const question = `Study all ${repositories.length} repositories again? They go one after another, and each one takes a while.`;
    if (!someWritten || window.confirm(question)) {
      await onStudyMany("all");
    }
  });
  const withoutBrief = useFormSubmit(() => onStudyMany("missing"));
  const error = all.error ?? withoutBrief.error;

  return (
    <div className="flex flex-col gap-1">
      <div className="flex flex-wrap items-end gap-2">
        <label className={`${LABEL_CLASS} min-w-40 flex-1`}>
          Repository
          <select value={picked ?? ""} onChange={event => onPick(event.target.value)} className={FIELD_CLASS}>
            {repositories.map(repository => (
              <option key={repository.name} value={repository.name}>
                {describeRepository(repository)}
              </option>
            ))}
          </select>
        </label>
        {superadmin && (
          <form onSubmit={all.submit}>
            <button type="submit" disabled={all.saving || allUnderWay} className={BUTTON_CLASS}>
              {someWritten ? "Rescan all" : "Scan all"}
            </button>
          </form>
        )}
        {superadmin && someWritten && missing > 0 && (
          <form onSubmit={withoutBrief.submit}>
            <button type="submit" disabled={withoutBrief.saving || allUnderWay} className={BUTTON_CLASS}>
              Scan missing ({missing})
            </button>
          </form>
        )}
      </div>
      {error && <p className="wrap-anywhere text-red-400 text-xs">{error}</p>}
    </div>
  );
};

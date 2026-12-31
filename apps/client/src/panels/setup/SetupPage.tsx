import type { ProjectOverview } from "@agent-office/api";

import { PREPARATION_CLASS, PREPARATION_LABEL } from "./const";

interface SetupPageProps {
  project: ProjectOverview;
}

export const SetupPage = ({ project: { name, preparation } }: SetupPageProps) => (
  <section aria-label={name} className="flex w-full shrink-0 snap-center flex-col gap-3 px-5">
    <div className="flex flex-wrap items-center gap-2">
      <h3 className="wrap-anywhere font-medium text-neutral-100">{name}</h3>
      <span className={`rounded-full px-2 py-0.5 text-xs ${PREPARATION_CLASS[preparation.state]}`}>
        {PREPARATION_LABEL[preparation.state]}
      </span>
    </div>
    <p className="wrap-anywhere text-neutral-300 text-sm">{preparation.note}</p>
  </section>
);

import type { PlanItem } from "@example-org/office-api";

import { PLAN_STEP_STATUS_LABEL, PLAN_STEP_TEXT_CLASS } from "./const";
import { PlanStepIcon } from "./PlanStepIcon";

interface PlanCardProps {
  items: PlanItem[];
}

/**
 * The task list someone in the conversation keeps, as it stands now.
 */
export const PlanCard = ({ items }: PlanCardProps) => (
  <ol
    aria-label="Task list"
    className="flex flex-col gap-2 rounded-xl border border-white/10 bg-white/[0.03] px-3 py-2.5"
  >
    {items.map(item => (
      <li key={item.content} className="flex items-center gap-2.5 text-sm">
        <PlanStepIcon status={item.status} />
        <span className={PLAN_STEP_TEXT_CLASS[item.status]}>{item.content}</span>
        <span className="sr-only">{PLAN_STEP_STATUS_LABEL[item.status]}</span>
      </li>
    ))}
  </ol>
);

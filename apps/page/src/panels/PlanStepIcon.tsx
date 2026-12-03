import type { PlanItemStatus } from "@example-org/office-api";

import { CheckIcon } from "./CheckIcon";

interface PlanStepIconProps {
  status: PlanItemStatus;
}

/**
 * A step's mark, as the desktop app draws it: a spinner while it is in progress, a dashed ring while
 * it waits, and a tick once it is done.
 */
export const PlanStepIcon = ({ status }: PlanStepIconProps) => {
  if (status === "in_progress") {
    return (
      <span className="size-3.5 shrink-0 animate-spin rounded-full border-2 border-neutral-600 border-t-neutral-200 motion-reduce:animate-none" />
    );
  }
  if (status === "pending") {
    return <span className="size-3.5 shrink-0 rounded-full border border-dashed border-neutral-500" />;
  }

  return (
    <span className="flex size-3.5 shrink-0 items-center justify-center rounded-full bg-(--accent) text-white">
      <CheckIcon />
    </span>
  );
};
